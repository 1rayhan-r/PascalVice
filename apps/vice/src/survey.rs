//! The opt-in performance survey: after a game the player chose to share, one
//! report of the card, CPU, resolution, settings and frame times goes to the
//! CheatoPascal survey, shared by every PascalVODKA-family build and told apart
//! by `fork`. No name, address or path is in it. Each report carries a proof
//! of work and today's date, which the survey checks to keep floods out.

use std::fmt::Write;
use std::hash::{BuildHasher, RandomState};
use std::io::Write as _;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

use crate::choices::Choices;
use crate::engine::Folders;
use crate::system;

const SURVEY: &str = "https://cheatopascal-survey.servitude.workers.dev/v1/report";
/// Which build sent the report; the survey keeps each fork's numbers apart.
const FORK: &str = "budgetvice-pv";
/// Leading zero bits the survey asks of SHA-256(body + "\n" + nonce).
const POW_BITS: u32 = 20;

/// What the engine's log says about the run.
#[derive(Debug, Default, PartialEq)]
pub struct Run {
    pub gpu: Option<String>,
    pub driver: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub upscaler: Option<String>,
    pub frame_gen: Option<String>,
    pub ram_gb: Option<f64>,
    /// The deepest frame-rate target step taken, and the steps up to it.
    pub rung: Option<u32>,
    pub rungs: Vec<String>,
    /// Medians over the world's present lines, not the menus'.
    pub frame_ms: Option<f64>,
    pub p99_ms: Option<f64>,
}

/// The text after `key` up to the next space or quote.
fn after<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let rest = &line[line.find(key)? + key.len()..];
    let rest = rest.strip_prefix('"').unwrap_or(rest);
    let end = rest.find([' ', '"', ',', ')']).unwrap_or(rest.len());
    Some(&rest[..end]).filter(|t| !t.is_empty())
}

/// The number after `key`, such as `median ` in `median 38.2,`.
fn number_after(line: &str, key: &str) -> Option<f64> {
    after(line, key)?.trim_end_matches(';').parse().ok()
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(f64::total_cmp);
    Some(v[v.len() / 2])
}

/// Reads the engine's log. Present lines count from the first frame that
/// draws like the world (1000 draws or more), so loading screens are left out.
pub fn read(log: &str) -> Run {
    let mut run = Run::default();
    let (mut world, mut medians, mut nines) = (false, Vec::new(), Vec::new());
    for line in log.lines() {
        if line.contains("host device: selected hardware adapter") {
            if let Some(name) = line.split("name=").nth(1).and_then(|r| r.split(" luid=").next()) {
                run.gpu = Some(name.trim().to_owned());
            }
            run.driver = after(line, "nvidia=").or_else(|| after(line, "driver_umd=")).map(str::to_owned);
        } else if run.width.is_none() && line.contains(" output") && line.contains("for a ") {
            if let Some((w, h)) = after(line, "for a ").and_then(|s| s.split_once('x')) {
                run.width = w.parse().ok();
                run.height = h.parse().ok();
            }
        } else if line.contains("upscaler=") && run.upscaler.is_none() {
            run.upscaler = after(line, "upscaler=").map(str::to_owned);
        } else if line.contains("frame generation: on") {
            run.frame_gen = Some(match after(line, "generated_each=") {
                Some("1") | None => "2x".to_owned(),
                Some(n) => format!("{}x", n.parse::<u32>().unwrap_or(1) + 1),
            });
        } else if line.contains("ram_mb=") && run.ram_gb.is_none() {
            run.ram_gb = number_after(line, "ram_mb=").map(|mb| (mb / 1024.0).round());
        } else if line.contains("frame-rate target:") && line.contains("; rung ") {
            if let Some(n) = after(line, "; rung ").and_then(|r| r.split('/').next()?.parse().ok()) {
                run.rung = Some(n);
                if let Some(ask) = line.rsplit("; ").next().filter(|a| a.starts_with("set.")) {
                    run.rungs.push(ask.trim().to_owned());
                }
            }
        }
        if !world
            && let Some(d) = after(line, "draws=").and_then(|d| d.parse::<u32>().ok())
        {
            world = d >= 1000;
        }
        if world && line.contains("times between presents over") {
            medians.extend(number_after(line, "median "));
            nines.extend(number_after(line, "99th "));
        }
    }
    if run.frame_gen.is_none() && log.contains("frame generation: off") {
        run.frame_gen = Some("off".to_owned());
    }
    run.frame_ms = median(medians);
    run.p99_ms = median(nines);
    run
}

fn text(out: &mut String, key: &str, value: &Option<String>) {
    if let Some(v) = value {
        let v: String = v.chars().filter(|c| !c.is_control() && *c != '"' && *c != '\\').collect();
        let _ = write!(out, ",\"{key}\":\"{v}\"");
    }
}

fn num(out: &mut String, key: &str, value: Option<f64>) {
    if let Some(v) = value.filter(|v| v.is_finite()) {
        let _ = write!(out, ",\"{key}\":{v}");
    }
}

/// The report as JSON.
pub fn report(id: &str, run: &Run, choices: &Choices, card_gib: Option<f64>, crashed: bool, played: Duration) -> String {
    let mut out = format!(
        "{{\"fork\":\"{FORK}\",\"day\":\"{}\",\"install_id\":\"{id}\",\"version\":\"{}\"",
        utc_day(std::time::SystemTime::now()),
        env!("CARGO_PKG_VERSION")
    );
    text(&mut out, "gpu", &run.gpu);
    num(&mut out, "vram_mb", card_gib.map(|g| (g * 1024.0).round()));
    text(&mut out, "driver", &run.driver);
    text(&mut out, "cpu", &system::cpu());
    num(&mut out, "cpu_threads", std::thread::available_parallelism().ok().map(|n| n.get() as f64));
    num(&mut out, "ram_gb", run.ram_gb);
    text(&mut out, "os", &Some("Windows".to_owned()));
    num(&mut out, "width", run.width.map(f64::from));
    num(&mut out, "height", run.height.map(f64::from));
    text(&mut out, "upscaler", &run.upscaler);
    text(&mut out, "frame_gen", &run.frame_gen);
    let target = choices.target().map(f64::from);
    num(&mut out, "target_fps", Some(target.unwrap_or(0.0)));
    num(&mut out, "rung", run.rung.map(f64::from));
    let rungs: Vec<String> = run.rungs.iter().map(|r| format!("\"{}\"", r.replace(['"', '\\'], ""))).collect();
    let _ = write!(out, ",\"rungs\":[{}]", rungs.join(","));
    num(&mut out, "frame_ms", run.frame_ms);
    num(&mut out, "p99_ms", run.p99_ms);
    num(&mut out, "minutes", Some((played.as_secs_f64() / 60.0 * 10.0).round() / 10.0));
    let _ = write!(out, ",\"crashed\":{crashed}");
    let preset: Vec<&str> = crate::choices::QUESTIONS
        .iter()
        .zip(&choices.answers)
        .map(|(q, &a)| q.answers[a].name)
        .collect();
    text(&mut out, "preset", &Some(preset.join("/")));
    out.push('}');
    out
}

/// The UTC date as YYYY-MM-DD, which the survey wants to match its own day.
fn utc_day(now: std::time::SystemTime) -> String {
    let days = now.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86_400) as i64;
    // Days since 1970-01-01 to a civil date (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// The nonce, in hex, that makes SHA-256(body + "\n" + nonce) start with
/// `bits` zero bits: about a million hashes at 20 bits, under a second here.
fn proof_of_work(body: &str, bits: u32) -> String {
    use sha2::{Digest, Sha256};
    let mut base = Sha256::new();
    base.update(body.as_bytes());
    base.update(b"\n");
    for n in 0u64.. {
        let nonce = format!("{n:x}");
        let mut h = base.clone();
        h.update(nonce.as_bytes());
        let d = h.finalize();
        if u32::from_be_bytes([d[0], d[1], d[2], d[3]]).leading_zeros() >= bits {
            return nonce;
        }
    }
    unreachable!()
}

/// A random id for this install, made once and kept beside `vice.ini`.
fn install_id(at: &Folders) -> Option<String> {
    let file = at.root.join("survey-id.txt");
    if let Ok(id) = std::fs::read_to_string(&file) {
        let id = id.trim();
        if id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Some(id.to_ascii_lowercase());
        }
    }
    let id = format!(
        "{:016x}{:016x}",
        RandomState::new().hash_one(0u8),
        RandomState::new().hash_one(1u8)
    );
    std::fs::write(&file, &id).ok()?;
    Some(id)
}

/// Sends the report of the game that just ended, if the player shares. Uses
/// Windows' own curl.exe in the background; a failure only means no report.
pub fn send(at: &Folders, choices: &Choices, crashed: bool, played: Duration) {
    if !choices.shares() || played < Duration::from_secs(60) {
        return;
    }
    let log = std::fs::read_to_string(at.logs().join("last.log")).unwrap_or_default();
    let run = read(&log);
    if run.gpu.is_none() {
        return;
    }
    let Some(id) = install_id(at) else { return };
    let body = report(&id, &run, choices, system::card().map(|(_, g)| g), crashed, played);
    // This runs on the game-start thread, not the window's; the work takes
    // about a second and must finish before a clean quit closes the launcher.
    // curl then carries on by itself.
    let nonce = proof_of_work(&body, POW_BITS);
    let curl = Path::new(&std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into()))
        .join("System32")
        .join("curl.exe");
    let pow = format!("x-pow: {nonce}");
    let child = Command::new(curl)
        .args(["-s", "-m", "15", "-o", "NUL", "-H", "content-type: application/json", "-H", &pow])
        .args(["--data-binary", "@-", SURVEY])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
    if let Ok(mut child) = child
        && let Some(mut input) = child.stdin.take()
    {
        let _ = input.write_all(body.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "\
x INFO larp_gpu::host: host device: selected hardware adapter name=NVIDIA GeForce GTX 1080 Ti luid=00000000:00014ccc usage=Gameplay driver_umd=32.0.15.8266 nvidia=\"582.66\" vendor=0x10de
x INFO vodka::hooks: hook: back-buffer block of 0x8000000 bytes for a 3440x1440 output, 2 of 2 budgets patched
x INFO larp_gpu::ram: PC memory: ram_mb=81846 ram_free_mb=49359
x INFO larp_gpu::dlssfg: MVFG frame generation: on, 1 generated to each frame of the title (2x) generated_each=1
x INFO larp_gpu::dlss: upscaler: the title made its FidelityFX context upscaler=\"FSR\" flags=0x29
x INFO larp_gpu::host: times between presents over 528 frames: shortest 4.2 ms, median 8.3, 95th percentile 9.1, 99th 28.0, longest 237.0
x WARN larp_gpu::host: hitch: frame interval exceeded threshold dt_ms=529.6 draws=4380
x INFO larp_gpu::host: times between presents over 126 frames: shortest 30.0 ms, median 38.4, 95th percentile 44.0, 99th 45.5, longest 60.0
x INFO larp_gpu::host: times between presents over 126 frames: shortest 30.0 ms, median 38.6, 95th percentile 44.0, 99th 46.1, longest 60.0
x INFO larp_gpu::target: frame-rate target: median 36.9 ms over 537 frames (0 left out), want 33.3 ms; rung 1/10; set.lod_scale=0.5
";

    #[test]
    fn reads_the_world_not_the_menus() {
        let run = read(LOG);
        assert_eq!(run.gpu.as_deref(), Some("NVIDIA GeForce GTX 1080 Ti"));
        assert_eq!(run.driver.as_deref(), Some("582.66"));
        assert_eq!((run.width, run.height), (Some(3440), Some(1440)));
        assert_eq!(run.upscaler.as_deref(), Some("FSR"));
        assert_eq!(run.frame_gen.as_deref(), Some("2x"));
        assert_eq!(run.ram_gb, Some(80.0));
        assert_eq!(run.frame_ms, Some(38.6));
        assert_eq!(run.p99_ms, Some(46.1));
        assert_eq!(run.rung, Some(1));
        assert_eq!(run.rungs, vec!["set.lod_scale=0.5".to_owned()]);
    }

    #[test]
    fn the_report_is_json_without_paths() {
        let choices = Choices::suggested(Some(11.0), (3440, 1440));
        let body = report(&"a".repeat(32), &read(LOG), &choices, Some(11.0), false, Duration::from_secs(600));
        assert!(body.starts_with("{\"fork\":\"budgetvice-pv\",\"day\":\"") && body.ends_with('}'));
        assert!(body.contains("\"install_id\":\"aaaa"));
        assert!(body.contains("\"gpu\":\"NVIDIA GeForce GTX 1080 Ti\""));
        assert!(body.contains("\"frame_ms\":38.6") && body.contains("\"minutes\":10"));
        assert!(body.contains("\"crashed\":false") && !body.contains(":\\\\"));
    }

    #[test]
    fn days_are_utc_dates() {
        use std::time::{Duration as D, UNIX_EPOCH};
        assert_eq!(utc_day(UNIX_EPOCH), "1970-01-01");
        assert_eq!(utc_day(UNIX_EPOCH + D::from_secs(951_782_400)), "2000-02-29");
        assert_eq!(utc_day(UNIX_EPOCH + D::from_secs(1_798_502_400)), "2026-12-29");
    }

    #[test]
    fn the_work_is_what_the_survey_checks() {
        use sha2::{Digest, Sha256};
        let nonce = proof_of_work("{\"a\":1}", 12);
        let d = Sha256::digest(format!("{{\"a\":1}}\n{nonce}").as_bytes());
        assert!(u32::from_be_bytes([d[0], d[1], d[2], d[3]]).leading_zeros() >= 12);
    }

    #[test]
    #[ignore]
    fn prints_a_real_report() {
        let log = std::fs::read_to_string(std::env::var("SURVEY_LOG").unwrap()).unwrap();
        let choices = Choices::suggested(Some(11.0), (3440, 1440));
        let body = report(&"0".repeat(32), &read(&log), &choices, Some(11.0), false, Duration::from_secs(180));
        let t = std::time::Instant::now();
        let nonce = proof_of_work(&body, POW_BITS);
        eprintln!("pow {:?}", t.elapsed());
        std::fs::write(std::env::var("SURVEY_OUT").unwrap(), format!("{nonce}\n{body}")).unwrap();
    }
}
