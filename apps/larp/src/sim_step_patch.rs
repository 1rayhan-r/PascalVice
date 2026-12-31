//! Optional in-memory simulation-step cap patch (`LARP_SIM_STEP_CAP_MS`).
//!
//! Clean-room port of `luciadesanta/vodka-simulation-patch` logic:
//! The title's build `1.0.2.1` clamps its simulation step to `1/15 s`
//! (`66.67 ms`). Below 15 FPS the game world falls behind real time (slow motion).
//! Setting `LARP_SIM_STEP_CAP_MS=150` raises that clamp to `150 ms`.
//!
//! VODKA pull request #5235 by VanderlanAlves (GPL-3.0-or-later). That one
//! overwrote the `1/15` itself, but the compiler shares the number: 64
//! instructions read it, and only [`CLAMPS`] limit a frame's time with it.
//! Among the others are colours unpacked from four bits (a division by 15) and
//! fades. So here the number stays, and the clamps alone are pointed at a
//! longer one the title already has ([`STEPS`]).
//!
//! Safety:
//! - Disabled when `LARP_SIM_STEP_CAP_MS` is unset, `0`, or `off`.
//! - Requires exact image size `0x0B06D000`.
//! - Verifies all three timing code signatures, every clamp's instruction and
//!   both numbers before the first write (`larp_loader::patch`).

const EXPECTED_IMAGE_SIZE: usize = 0x0B06_D000;
const CAP_RVA: usize = 0x0615_9EC0;
const RATE_SITE_1_RVA: usize = 0x01E0_FC62;
const RATE_SITE_2_RVA: usize = 0x0224_359A;
const RATE_SITE_3_RVA: usize = 0x0224_1FDB;

const MIN_CAP_MS: f32 = 66.666_67;
const MAX_CAP_MS: f32 = 250.0;
/// The bits of the title's `1/15`.
const STOCK_CAP: u32 = 0x3D88_8889;

/// The loads of the cap that are followed by `vminss` with a frame's time: the
/// instruction's RVA and its bytes before the displacement. Each is 8 long.
const CLAMPS: [(usize, [u8; 4]); 3] = [
    (0x0008_DF76, [0xC5, 0xFA, 0x10, 0x05]), // vmovss xmm0, [rip + d]
    (0x0222_6045, [0xC5, 0xFA, 0x10, 0x1D]), // vmovss xmm3, [rip + d]
    (0x0222_6833, [0xC5, 0xFA, 0x10, 0x05]), // vmovss xmm0, [rip + d]
];
const LOAD_LEN: usize = 8;

/// Steps in the title's read-only data, longest first: milliseconds, RVA.
const STEPS: [(f32, usize); 6] = [
    (250.0, 0x0615_9CA4),
    (200.0, 0x0615_9F8C),
    (150.0, 0x0615_A224),
    (125.0, 0x0615_A6B8),
    (100.0, 0x0615_9DFC),
    (80.0, 0x0615_D810),
];

/// The longest of [`STEPS`] that is no longer than asked for.
fn step_for(cap_ms: f32) -> Option<(f32, usize)> {
    STEPS.into_iter().find(|s| s.0 <= cap_ms)
}

/// The load at `at` reading from `from`.
fn load(at: usize, code: [u8; 4], from: usize) -> [u8; LOAD_LEN] {
    // Both lie in one image of under 2 GB: the distance fits.
    let d = (from as i64 - (at + LOAD_LEN) as i64) as i32;
    let mut bytes = [0; LOAD_LEN];
    bytes[..4].copy_from_slice(&code);
    bytes[4..].copy_from_slice(&d.to_le_bytes());
    bytes
}

/// Parses `LARP_SIM_STEP_CAP_MS`. Returns `None` when unset, `0`, `off`, or invalid.
/// Numeric values are clamped to `66.67..=250.0` ms.
pub fn parse_cap_ms(raw: Option<&str>) -> Option<f32> {
    let text = raw?.trim();
    if text.is_empty() || matches!(text.to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no") {
        return None;
    }
    let val = text.parse::<f32>().ok()?;
    if !val.is_finite() || val <= 0.0 {
        return None;
    }
    Some(val.clamp(MIN_CAP_MS, MAX_CAP_MS))
}

fn site1_valid(bytes: &[u8]) -> bool {
    bytes.len() == 6
        && ((bytes == [0x8B, 0x87, 0x10, 0x02, 0x00, 0x00]) || (bytes[0] == 0xB8 && bytes[5] == 0x90))
}

fn site2_valid(bytes: &[u8]) -> bool {
    bytes.len() == 6
        && ((bytes == [0x8B, 0x86, 0x10, 0x02, 0x00, 0x00]) || (bytes[0] == 0xB8 && bytes[5] == 0x90))
}

fn site3_valid(bytes: &[u8]) -> bool {
    bytes.len() == 7
        && ((bytes[..6] == [0x83, 0xB8, 0x10, 0x02, 0x00, 0x00])
            || (bytes[0] == 0xB8 && bytes[5] == 0xEB && bytes[6] == 0x0D))
}

/// Checks the image's size, the timing code, the clamps, the cap and the number
/// at `step` (RVA, milliseconds) that is to take its place.
///
/// # Safety
/// `[base, base + image_size)` must be the mapped title image before title code executes.
pub unsafe fn verify_signatures(base: usize, image_size: usize, step: (f32, usize)) -> Result<(), &'static str> {
    if image_size != EXPECTED_IMAGE_SIZE {
        return Err("image size does not match the title's build 1.0.2.1 (0x0B06D000)");
    }
    let read = |rva: usize, len: usize| -> Result<&[u8], &'static str> {
        let end = rva.checked_add(len).ok_or("RVA overflow")?;
        if end > image_size {
            return Err("signature offset outside mapped image");
        }
        let ptr = base.checked_add(rva).ok_or("base address overflow")?;
        // SAFETY: range verified inside `[base, base + image_size)`.
        Ok(unsafe { std::slice::from_raw_parts(ptr as *const u8, len) })
    };
    // SAFETY: delegated to caller.
    let s1 = read(RATE_SITE_1_RVA, 6)?;
    let s2 = read(RATE_SITE_2_RVA, 6)?;
    let s3 = read(RATE_SITE_3_RVA, 7)?;
    if !site1_valid(s1) || !site2_valid(s2) || !site3_valid(s3) {
        return Err("timing code signatures do not match the title's build 1.0.2.1");
    }
    for (at, code) in CLAMPS {
        if read(at, LOAD_LEN)? != load(at, code, CAP_RVA) {
            return Err("a clamp of the simulation step is not the title's own code");
        }
    }
    if read(CAP_RVA, 4)? != STOCK_CAP.to_le_bytes() {
        return Err("the simulation cap is not the title's 1/15 s");
    }
    if read(step.1, 4)? != (step.0 / 1000.0).to_le_bytes() {
        return Err("the longer step is not where the title has it");
    }
    Ok(())
}

/// Applies `LARP_SIM_STEP_CAP_MS` if set and all build checks pass.
///
/// # Safety
/// `[base, base + image_size)` must be the mapped, idle title image.
pub unsafe fn install_from_env(base: usize, image_size: usize) {
    let raw = std::env::var("LARP_SIM_STEP_CAP_MS").ok();
    let Some(target_ms) = parse_cap_ms(raw.as_deref()) else {
        return;
    };
    let Some(step) = step_for(target_ms) else {
        tracing::info!(asked_ms = target_ms, "sim-step patch: nothing between the title's own cap and this; left as it is");
        return;
    };
    // SAFETY: delegated to caller.
    if let Err(why) = unsafe { verify_signatures(base, image_size, step) } {
        tracing::warn!(reason = why, "sim-step patch skipped; memory left untouched");
        return;
    }
    for (n, (at, code)) in CLAMPS.into_iter().enumerate() {
        // SAFETY: image is mapped and idle; `larp_loader::patch` verifies the old
        // bytes and handles `VirtualProtect` + `FlushInstructionCache`.
        if let Err(error) = unsafe { larp_loader::patch(base + at, &load(at, code, CAP_RVA), &load(at, code, step.1)) } {
            tracing::warn!(%error, clamps_changed = n, "sim-step patch failed");
            return;
        }
    }
    tracing::info!(
        old_ms = format_args!("{MIN_CAP_MS:.2}"),
        new_ms = format_args!("{:.2}", step.0),
        clamps = CLAMPS.len(),
        "sim-step patch applied (LARP_SIM_STEP_CAP_MS)"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_parsing_and_clamping() {
        assert_eq!(parse_cap_ms(None), None);
        assert_eq!(parse_cap_ms(Some("")), None);
        assert_eq!(parse_cap_ms(Some("   ")), None);
        assert_eq!(parse_cap_ms(Some("0")), None);
        assert_eq!(parse_cap_ms(Some("0.0")), None);
        assert_eq!(parse_cap_ms(Some("-0.0")), None);
        assert_eq!(parse_cap_ms(Some("off")), None);
        assert_eq!(parse_cap_ms(Some("OFF")), None);
        assert_eq!(parse_cap_ms(Some("False")), None);
        assert_eq!(parse_cap_ms(Some("NO")), None);
        assert_eq!(parse_cap_ms(Some("invalid")), None);
        assert_eq!(parse_cap_ms(Some("NaN")), None);
        assert_eq!(parse_cap_ms(Some("inf")), None);
        assert_eq!(parse_cap_ms(Some("-inf")), None);
        assert_eq!(parse_cap_ms(Some("-5")), None);
        assert_eq!(parse_cap_ms(Some("1")), Some(MIN_CAP_MS));
        assert_eq!(parse_cap_ms(Some("30")), Some(MIN_CAP_MS));
        assert_eq!(parse_cap_ms(Some("66.66")), Some(MIN_CAP_MS));
        assert_eq!(parse_cap_ms(Some("100.5")), Some(100.5));
        assert_eq!(parse_cap_ms(Some("150")), Some(150.0));
        assert_eq!(parse_cap_ms(Some(" 150 ")), Some(150.0));
        assert_eq!(parse_cap_ms(Some("250")), Some(MAX_CAP_MS));
        assert_eq!(parse_cap_ms(Some("500")), Some(MAX_CAP_MS));
        assert_eq!(parse_cap_ms(Some("1e10")), Some(MAX_CAP_MS));
    }

    #[test]
    fn signature_helpers_accept_stock_and_patched_only() {
        assert!(site1_valid(&[0x8B, 0x87, 0x10, 0x02, 0x00, 0x00]));
        assert!(site1_valid(&[0xB8, 0x01, 0x00, 0x00, 0x00, 0x90]));
        assert!(!site1_valid(&[0x90, 0x90, 0x90, 0x90, 0x90, 0x90]));
        assert!(!site1_valid(&[0x8B, 0x87, 0x10, 0x02, 0x00]));

        assert!(site2_valid(&[0x8B, 0x86, 0x10, 0x02, 0x00, 0x00]));
        assert!(site2_valid(&[0xB8, 0x02, 0x00, 0x00, 0x00, 0x90]));
        assert!(!site2_valid(&[0x8B, 0x87, 0x10, 0x02, 0x00, 0x00]));

        assert!(site3_valid(&[0x83, 0xB8, 0x10, 0x02, 0x00, 0x00, 0x00]));
        assert!(site3_valid(&[0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x0D]));
        assert!(!site3_valid(&[0x83, 0xB8, 0x10, 0x02, 0x00, 0x00]));
        assert!(!site3_valid(&[0x90; 7]));
    }

    #[test]
    fn the_step_is_the_longest_not_over_what_was_asked() {
        assert_eq!(step_for(MIN_CAP_MS), None);
        assert_eq!(step_for(100.0).unwrap().0, 100.0);
        assert_eq!(step_for(149.9).unwrap().0, 125.0);
        assert_eq!(step_for(MAX_CAP_MS).unwrap().0, 250.0);
        assert!(STEPS.is_sorted_by(|a, b| a.0 > b.0));
    }

    #[test]
    fn a_clamps_load_is_the_titles_and_only_its_displacement_changes() {
        // From the title's build 1.0.2.1.
        let [a, b, c] = CLAMPS.map(|(at, code)| load(at, code, CAP_RVA));
        assert_eq!(a, [0xC5, 0xFA, 0x10, 0x05, 0x42, 0xBF, 0x0C, 0x06]);
        assert_eq!(b, [0xC5, 0xFA, 0x10, 0x1D, 0x73, 0x3E, 0xF3, 0x03]);
        assert_eq!(c, [0xC5, 0xFA, 0x10, 0x05, 0x85, 0x36, 0xF3, 0x03]);
        for (at, code) in CLAMPS {
            for (_, from) in STEPS {
                let new = load(at, code, from);
                assert_eq!(new[..4], code);
                let d = i32::from_le_bytes(new[4..].try_into().unwrap());
                assert_eq!(at as i64 + LOAD_LEN as i64 + i64::from(d), from as i64);
            }
        }
    }

    #[test]
    fn the_cap_is_the_titles_fifteenth() {
        assert_eq!(f32::from_bits(STOCK_CAP), 1.0 / 15.0);
    }

    #[test]
    fn verify_signatures_rejects_wrong_image_size_and_overflow() {
        let dummy = [0u8; 16];
        let err = unsafe { verify_signatures(dummy.as_ptr() as usize, dummy.len(), STEPS[0]) }.unwrap_err();
        assert!(err.contains("0x0B06D000"));

        let overflow = unsafe { verify_signatures(usize::MAX - 8, EXPECTED_IMAGE_SIZE, STEPS[0]) }.unwrap_err();
        assert!(overflow.contains("overflow"));
    }
}
