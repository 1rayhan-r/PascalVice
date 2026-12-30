//! Card memory of ours that Windows has moved into ordinary memory.
//!
//! When the card runs short, Windows puts some of it into the PC's memory and
//! may leave it there after there is room again. The card then reads it over
//! the bus: slow, not wrong. DXGI still counts it as the card's own, so our
//! other memory lines cannot show it. The counter behind Task Manager's
//! "Shared GPU memory" does. This only writes to the log.
//!
//! From Tequila (recompdev, GPL-3.0) 0a473860 `render/strayed.rs`, which
//! adapted it from Darner (trustno1-coder, GPL-3.0-or-later) dadeba34 and
//! 8217d0a5. Their recovery, which moves textures back, is not ported.
//!
//! `LARP_LOG_MOVED_MEMORY=0` turns it off.

use std::sync::Once;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Duration;

use windows_sys::Win32::System::Performance::*;

const EVERY: Duration = Duration::from_secs(5);
/// The two figures are not from the same moment, so less than this is noise.
const WORTH_A_LINE: u64 = 64 << 20;

static BYTES: AtomicU64 = AtomicU64::new(0);

/// Bytes of ours that count as the card's and lay outside at the last look.
pub(crate) fn bytes() -> u64 {
    BYTES.load(Relaxed)
}

/// Looks from now on, on a thread of its own: Windows can be slow to answer.
pub(crate) fn begin() {
    static BEGUN: Once = Once::new();
    BEGUN.call_once(|| {
        let off = std::env::var("LARP_LOG_MOVED_MEMORY").is_ok_and(|v| matches!(v.trim(), "0" | "off" | "false" | "no"));
        if !off && !crate::host::on_wine() {
            let _ = std::thread::Builder::new().name("larp-moved-memory".into()).spawn(watch);
        }
    });
}

fn watch() {
    let Some(host) = crate::host::host() else { return };
    // SAFETY: a plain question to the host's device.
    let luid = unsafe { host.device.GetAdapterLuid() };
    let mut counter = None;
    // The counter can come after the process has used the card for a while.
    for _ in 0..12 {
        std::thread::sleep(EVERY);
        counter = Counter::of(luid.HighPart as u32, luid.LowPart);
        if counter.is_some() {
            break;
        }
    }
    let Some(counter) = counter else {
        tracing::info!("card memory moved out by Windows: this PC has no counter for it");
        return;
    };
    let (mut usual, mut said) = (None, 0);
    loop {
        std::thread::sleep(EVERY);
        let Some((shared, [_, beside])) = counter.read().zip(host.video_memory_groups()) else { continue };
        let now = outside(shared, beside[1], &mut usual);
        BYTES.store(now, Relaxed);
        if worth_a_line(said, now) {
            tracing::info!(moved_mb = now >> 20, before_mb = said >> 20, "card memory moved out by Windows");
            said = now;
        }
    }
}

fn worth_a_line(said: u64, now: u64) -> bool {
    said.abs_diff(now) >= WORTH_A_LINE
}

/// The counter has `shared`, DXGI `beside`. A little more is always there that
/// is not ours to place: the least there ever was.
fn outside(shared: u64, beside: u64, usual: &mut Option<u64>) -> u64 {
    let more = shared.saturating_sub(beside);
    let least = usual.map_or(more, |u| u.min(more));
    *usual = Some(least);
    more - least
}

/// `\GPU Process Memory(..)\Shared Usage` of this process.
struct Counter {
    query: PDH_HQUERY,
    counter: PDH_HCOUNTER,
}

impl Counter {
    fn of(high: u32, low: u32) -> Option<Counter> {
        let path = format!(
            "\\GPU Process Memory(pid_{}_luid_0x{high:08X}_0x{low:08X}_phys_0)\\Shared Usage\0",
            std::process::id()
        );
        let path: Vec<u16> = path.encode_utf16().collect();
        let mut it = Counter { query: std::ptr::null_mut(), counter: std::ptr::null_mut() };
        // SAFETY: room for both handles, and a null-terminated UTF-16 string.
        unsafe {
            if PdhOpenQueryW(std::ptr::null(), 0, &mut it.query) != 0 {
                return None;
            }
            if PdhAddEnglishCounterW(it.query, path.as_ptr(), 0, &mut it.counter) != 0 {
                return None;
            }
        }
        it.read().map(|_| it)
    }

    fn read(&self) -> Option<u64> {
        let mut value = PDH_FMT_COUNTERVALUE::default();
        // SAFETY: the query's own counter, and room for the value, asked for as a large integer.
        unsafe {
            let good = PdhCollectQueryData(self.query) == 0
                && PdhGetFormattedCounterValue(self.counter, PDH_FMT_LARGE, std::ptr::null_mut(), &mut value) == 0
                && value.CStatus <= 1;
            good.then(|| value.Anonymous.largeValue.max(0) as u64)
        }
    }
}

impl Drop for Counter {
    fn drop(&mut self) {
        if !self.query.is_null() {
            // SAFETY: opened in `of`, and nobody has it any more.
            unsafe { PdhCloseQuery(self.query) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_always_there_does_not_count() {
        let mut usual = None;
        let seen = [(1748, 1720), (1717, 1689), (2607, 1745), (1773, 1745)]
            .map(|(shared, beside)| outside(shared, beside, &mut usual));
        assert_eq!(seen, [0, 0, 834, 0]);
    }

    #[test]
    fn small_changes_are_not_said_and_a_return_is() {
        assert!(!worth_a_line(0, WORTH_A_LINE - 1));
        assert!(worth_a_line(0, WORTH_A_LINE));
        assert!(worth_a_line(WORTH_A_LINE, 0));
    }
}
