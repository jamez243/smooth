//! The overall volume of the GoXLR-Sonar bridge, which it keeps in shared memory. It is only read here.
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Memory::*;
use windows::Win32::System::SystemInformation::GetTickCount64;

const NAME: PCWSTR = w!("Local\\JamesSonarBridge");
const SIZE: usize = 24;
/// The bridge writes every 20 to 30 ms; after this many it is gone.
const STALE: u64 = 2000;

/// What the bridge says at `now`, from 0 to 1, if it is alive.
fn parse(b: &[u8; SIZE], now: u64) -> Option<f32> {
    let u32_at = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    let at = u32_at(16) as u64 | (u32_at(20) as u64) << 32;
    (b.starts_with(b"JSBV") && u32_at(4) == 1 && now.abs_diff(at) < STALE).then(|| u32_at(8).min(1000) as f32 / 1000.0)
}

/// A look into its memory. Kept only while the volume is on show, so that a new bridge is always found.
pub struct Bridge(MEMORY_MAPPED_VIEW_ADDRESS);
impl Bridge {
    /// `None` unless the bridge is alive.
    pub fn open() -> Option<Self> {
        Self::named(NAME)
    }
    fn named(name: PCWSTR) -> Option<Self> {
        let b = unsafe {
            let h = OpenFileMappingW(FILE_MAP_READ.0, false, name).ok()?;
            let v = MapViewOfFile(h, FILE_MAP_READ, 0, 0, SIZE);
            // The view stays without it.
            let _ = CloseHandle(h);
            v
        };
        (!b.Value.is_null()).then_some(Self(b)).filter(|b| b.level().is_some())
    }
    /// The overall volume from 0 to 1; `None` once the bridge has stopped.
    pub fn level(&self) -> Option<f32> {
        // In steps of eight bytes, so that the time is never half old and half new.
        let p = self.0.Value as *const [u64; SIZE / 8];
        let words = unsafe { [(&raw const (*p)[0]).read_volatile(), (&raw const (*p)[1]).read_volatile(), (&raw const (*p)[2]).read_volatile()] };
        let mut b = [0; SIZE];
        for (to, w) in b.as_chunks_mut().0.iter_mut().zip(words) {
            *to = w.to_ne_bytes();
        }
        parse(&b, unsafe { GetTickCount64() })
    }
}
impl Drop for Bridge {
    fn drop(&mut self) {
        let _ = unsafe { UnmapViewOfFile(self.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::INVALID_HANDLE_VALUE;

    fn block(volume: u32, at: u64) -> [u8; SIZE] {
        let mut b = [0; SIZE];
        b[..4].copy_from_slice(b"JSBV");
        b[4] = 1;
        b[8..12].copy_from_slice(&volume.to_le_bytes());
        b[16..].copy_from_slice(&at.to_le_bytes());
        b
    }

    #[test]
    fn what_the_bridge_says() {
        // More than 32 bits of milliseconds: a computer that has been on for two months.
        let now = 5_000_000_000;
        assert_eq!(parse(&block(425, now - 25), now), Some(0.425));
        assert_eq!(parse(&block(0, now), now), Some(0.0));
        assert_eq!(parse(&block(1000, now), now), Some(1.0));
        assert_eq!(parse(&block(70_000, now), now), Some(1.0), "more than all of it");
    }
    #[test]
    fn what_is_not_the_bridge() {
        let now = 5_000_000_000;
        let changed = |i: usize, v: u8| {
            let mut b = block(500, now);
            b[i] = v;
            parse(&b, now)
        };
        assert_eq!(changed(0, b'X'), None, "magic");
        assert_eq!(changed(4, 2), None, "version");
        assert_eq!(parse(&block(500, now - 1999), now), Some(0.5));
        assert_eq!(parse(&block(500, now - 2000), now), None, "stale");
        assert_eq!(parse(&[0; SIZE], 0), None, "not filled in yet");
    }
    /// The whole way through the memory: not there, alive, turned, stopped, gone.
    #[test]
    fn a_bridge_comes_and_goes() {
        let name = w!("Local\\SmoothSonarTest");
        assert!(Bridge::named(name).is_none());
        unsafe {
            let h = CreateFileMappingW(INVALID_HANDLE_VALUE, None, PAGE_READWRITE, 0, SIZE as u32, name).unwrap();
            let v = MapViewOfFile(h, FILE_MAP_WRITE, 0, 0, SIZE);
            let write = |b| (v.Value as *mut [u8; SIZE]).write_volatile(b);
            assert!(Bridge::named(name).is_none(), "empty");
            write(block(300, GetTickCount64()));
            let b = Bridge::named(name).unwrap();
            assert_eq!(b.level(), Some(0.3));
            write(block(320, GetTickCount64()));
            assert_eq!(b.level(), Some(0.32));
            write(block(320, GetTickCount64().wrapping_sub(STALE)));
            assert_eq!(b.level(), None);
            assert!(Bridge::named(name).is_none(), "stale");
            drop(b);
            let _ = UnmapViewOfFile(v);
            let _ = CloseHandle(h);
        }
        assert!(Bridge::named(name).is_none());
    }
}
