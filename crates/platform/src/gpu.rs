//! How much memory of the graphics card is in use, by all programs together.
use windows::core::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::Performance::*;

/// Used and total bytes of the card with the most memory of its own.
pub fn memory() -> Option<(u64, u64)> {
    let (total, luid) = unsafe {
        let f: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        let cards = (0..).map_while(|i| f.EnumAdapters1(i).ok()).filter_map(|a| a.GetDesc1().ok());
        let d = cards.max_by_key(|d| d.DedicatedVideoMemory)?;
        (d.DedicatedVideoMemory as u64, format!("luid_0x{:08x}_0x{:08x}_", d.AdapterLuid.HighPart, d.AdapterLuid.LowPart))
    };
    let used = counters(w!("\\GPU Adapter Memory(*)\\Dedicated Usage"))?.into_iter().filter(|(n, _)| n.to_lowercase().starts_with(&luid)).map(|x| x.1.max(0) as u64).sum();
    (total > 0).then_some((used, total))
}

/// Every instance of a counter that needs only one look.
fn counters(path: PCWSTR) -> Option<Vec<(String, i64)>> {
    unsafe {
        let mut q = PDH_HQUERY::default();
        if PdhOpenQueryW(None, 0, &mut q) != 0 {
            return None;
        }
        let read = || {
            let mut c = PDH_HCOUNTER::default();
            if PdhAddEnglishCounterW(q, path, 0, &mut c) != 0 || PdhCollectQueryData(q) != 0 {
                return None;
            }
            let (mut size, mut count) = (0u32, 0u32);
            if PdhGetFormattedCounterArrayW(c, PDH_FMT_LARGE, &mut size, &mut count, None) != PDH_MORE_DATA {
                return None;
            }
            // The names lie behind the items, in the same piece of memory; u64 keeps it aligned.
            let mut buf = vec![0u64; (size as usize).div_ceil(8)];
            let items = buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
            if PdhGetFormattedCounterArrayW(c, PDH_FMT_LARGE, &mut size, &mut count, Some(items)) != 0 {
                return None;
            }
            let good = std::slice::from_raw_parts(items, count as usize).iter().filter(|i| i.FmtValue.CStatus <= 1);
            Some(good.map(|i| (i.szName.to_string().unwrap_or_default(), i.FmtValue.Anonymous.largeValue)).collect())
        };
        let v = read();
        PdhCloseQuery(q);
        v
    }
}
