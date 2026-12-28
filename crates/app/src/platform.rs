//! The few things that differ between Windows and Linux.

use std::path::PathBuf;

/// Where settings, logs and results go: next to the program if possible.
pub fn data_folder() -> PathBuf {
    let beside = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from));
    if let Some(dir) = beside {
        let probe = dir.join(".terracognita-write-test");
        if std::fs::write(&probe, b"").is_ok() {
            let _ = std::fs::remove_file(probe);
            return dir;
        }
    }
    let dir = std::env::temp_dir().join("TerraCognita");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// Shows an error to someone who has no console window open.
pub fn show_error(message: &str) {
    eprintln!("{message}");
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
        use windows::core::{HSTRING, w};
        // SAFETY: both strings outlive the call, and no owner window is passed.
        unsafe {
            MessageBoxW(
                None,
                &HSTRING::from(message),
                w!("TerraCognita"),
                MB_OK | MB_ICONERROR,
            );
        }
    }
}

/// Memory used by this program, in bytes.
#[cfg(windows)]
pub fn process_memory() -> Option<u64> {
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows::Win32::System::Threading::GetCurrentProcess;
    let mut c = PROCESS_MEMORY_COUNTERS::default();
    let size = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    // SAFETY: `c` is valid for writing and `size` is its exact size.
    unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut c, size) }.ok()?;
    Some(c.WorkingSetSize as u64)
}

#[cfg(not(windows))]
pub fn process_memory() -> Option<u64> {
    let text = std::fs::read_to_string("/proc/self/statm").ok()?;
    Some(text.split_whitespace().nth(1)?.parse::<u64>().ok()? * 4096)
}

/// Memory on the graphics card, in bytes. wgpu does not report this.
#[cfg(windows)]
pub fn card_memory(vendor: u32, device: u32) -> Option<u64> {
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1};
    // SAFETY: plain calls to DXGI; every object is released when dropped.
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        (0..)
            .map_while(|i| factory.EnumAdapters1(i).ok())
            .filter_map(|a| a.GetDesc1().ok())
            .find(|d| d.VendorId == vendor && d.DeviceId == device)
            .map(|d| d.DedicatedVideoMemory as u64)
    }
}

#[cfg(not(windows))]
pub fn card_memory(_vendor: u32, _device: u32) -> Option<u64> {
    None
}

/// Tells the system that this thread is less urgent than the window's.
pub fn give_way() {
    #[cfg(windows)]
    {
        use windows::Win32::System::Threading::{
            GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL,
        };
        // SAFETY: the handle stands for the calling thread, and is valid in it.
        let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL) };
    }
}
