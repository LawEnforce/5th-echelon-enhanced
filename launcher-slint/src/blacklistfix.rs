//! BlacklistFix preferences and external Windows CPU affinity monitor.
use serde::{Deserialize, Serialize};

pub const VERSION: &str = "0.1.0-dev";
pub const AFFINITY_DELAYS: [u32; 8] = [0, 15, 30, 45, 60, 75, 90, 120];
pub const DEFAULT_AFFINITY_DELAY: u32 = 60;

/// The monitor checks the system affinity mask of the actual game process.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AffinityMode {
    #[default]
    Auto,
    Manual,
    All,
}

impl AffinityMode {
    pub const OPTIONS: [(Self, &'static str, &'static str); 3] = [
        (Self::Auto, "auto", "Automatic (recommended)"),
        (Self::Manual, "manual", "Manual"),
        (Self::All, "all", "All available logical processors"),
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Manual => "manual",
            Self::All => "all",
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Preferences {
    pub affinity: bool,
    pub borderless: bool,
    pub affinity_mode: AffinityMode,
    pub manual_processors: usize,
    pub affinity_delay_seconds: u32,
}

impl Default for Preferences {
    fn default() -> Self {
        Self { affinity: false, borderless: false, affinity_mode: AffinityMode::Auto, manual_processors: 8, affinity_delay_seconds: DEFAULT_AFFINITY_DELAY }
    }
}

/// Estimate available parallelism for the launcher, not the game's actual affinity mask.
pub fn available_processors() -> Option<usize> {
    std::thread::available_parallelism().ok().map(|n| n.get())
}

/// Model name reported by the processor, not a hardcoded hardware profile.
pub fn processor_model() -> Option<&'static str> {
    static MODEL: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    MODEL.get_or_init(read_processor_model).as_deref()
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64", test))]
fn clean_processor_model(bytes: &[u8]) -> Option<String> {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    let raw = std::str::from_utf8(&bytes[..end]).ok()?;
    if raw.chars().any(|c| c.is_control() && !c.is_ascii_whitespace()) {
        return None;
    }
    let model = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    (!model.is_empty()).then_some(model)
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn read_processor_model() -> Option<String> {
    #[cfg(target_arch = "x86")]
    use std::arch::x86::__cpuid;
    #[cfg(target_arch = "x86_64")]
    use std::arch::x86_64::__cpuid;
    // CPUID's extended brand leaves are optional. Check availability first.
    #[allow(unused_unsafe)]
    unsafe {
        if __cpuid(0x8000_0000).eax < 0x8000_0004 {
            return None;
        }
        let mut bytes = [0u8; 48];
        for (i, leaf) in (0x8000_0002..=0x8000_0004).enumerate() {
            let regs = __cpuid(leaf);
            for (j, word) in [regs.eax, regs.ebx, regs.ecx, regs.edx].into_iter().enumerate() {
                let at = i * 16 + j * 4;
                bytes[at..at + 4].copy_from_slice(&word.to_le_bytes());
            }
        }
        clean_processor_model(&bytes)
    }
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn read_processor_model() -> Option<String> { None }

/// Read-only inventory of DXGI-visible hardware graphics adapters.
#[derive(Debug)]
pub struct GraphicsAdapter {
    pub name: String,
    pub dedicated_bytes: u64,
    pub vendor_id: u32,
    pub device_id: u32,
}

pub fn graphics_adapters() -> Result<&'static [GraphicsAdapter], &'static str> {
    static ADAPTERS: std::sync::OnceLock<Result<Vec<GraphicsAdapter>, &'static str>> = std::sync::OnceLock::new();
    ADAPTERS.get_or_init(read_graphics_adapters).as_ref().map(Vec::as_slice).map_err(|e| *e)
}

#[cfg(any(target_os = "windows", test))]
fn adapter_name(description: &[u16]) -> Option<String> {
    let end = description.iter().position(|&c| c == 0).unwrap_or(description.len());
    let name = String::from_utf16_lossy(&description[..end]);
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    (!name.is_empty()).then_some(name)
}

#[cfg(target_os = "windows")]
fn read_graphics_adapters() -> Result<Vec<GraphicsAdapter>, &'static str> {
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_DESC1,
        DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_ERROR_NOT_FOUND,
    };
    // SAFETY: DXGI returns owned COM interfaces and fills a valid local descriptor.
    // No rendering device is created; enumeration does not change graphics preferences.
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().map_err(|_| "Graphics adapter detection unavailable")?;
        let mut adapters = Vec::new();
        let mut index = 0u32;
        loop {
            let adapter = match factory.EnumAdapters1(index) {
                Ok(adapter) => adapter,
                Err(e) if e.code() == DXGI_ERROR_NOT_FOUND => break,
                Err(_) => return Err("Graphics adapter detection unavailable"),
            };
            index = index.checked_add(1).ok_or("Graphics adapter detection unavailable")?;
            let mut desc = DXGI_ADAPTER_DESC1::default();
            adapter.GetDesc1(&mut desc).map_err(|_| "Graphics adapter detection unavailable")?;
            if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
                continue;
            }
            adapters.push(GraphicsAdapter {
                name: adapter_name(&desc.Description).unwrap_or_default(),
                dedicated_bytes: desc.DedicatedVideoMemory as u64,
                vendor_id: desc.VendorId,
                device_id: desc.DeviceId,
            });
        }
        Ok(adapters)
    }
}

#[cfg(not(target_os = "windows"))]
fn read_graphics_adapters() -> Result<Vec<GraphicsAdapter>, &'static str> {
    Err("Graphics adapter detection unavailable")
}

/// Compatibility policy for the launcher's renderer only. Intel Haswell and Broadwell
/// are candidates for the old OpenGL borderless-window presentation defect. This does
/// not diagnose an individual driver, select the game's GPU or change its renderer.
#[cfg(any(target_os = "windows", test))]
fn legacy_intel_renderer(vendor: u32, device: u32) -> bool {
    vendor == 0x8086 && matches!(device & 0xff00, 0x0400 | 0x0a00 | 0x0c00 | 0x0d00 | 0x1600)
}

#[cfg(any(target_os = "windows", test))]
fn choose_launcher_backend(explicit_backend: bool, requested: Option<&str>, legacy_intel: bool) -> Option<&'static str> {
    if explicit_backend { return None; }
    match requested {
        Some("software") => Some("winit-software"),
        Some("opengl") => Some("winit-femtovg"),
        _ if legacy_intel => Some("winit-software"),
        _ => None,
    }
}

/// Select before creating the first Slint component. Respect external overrides, and
/// retain upstream's automatic renderer fallback on other systems.
#[cfg(target_os = "windows")]
pub fn configure_launcher_renderer() {
    let explicit = std::env::var_os("SLINT_BACKEND").is_some();
    let requested = std::env::var("FE_RENDERER").ok();
    let legacy = match graphics_adapters() {
        Ok(adapters) => {
            for a in adapters {
                tracing::info!("BlacklistFix launcher GPU: {:04x}:{:04x} {}", a.vendor_id, a.device_id, a.name);
            }
            adapters.iter().any(|a| legacy_intel_renderer(a.vendor_id, a.device_id))
        }
        Err(e) => { tracing::warn!("BlacklistFix launcher GPU probe: {e}"); false }
    };
    if let Some(backend) = choose_launcher_backend(explicit, requested.as_deref(), legacy) {
        std::env::set_var("SLINT_BACKEND", backend);
    }
    tracing::info!("BlacklistFix launcher renderer request: {}; legacy Intel policy: {}; explicit backend: {}",
        std::env::var("SLINT_BACKEND").unwrap_or_else(|_| "automatic".into()), legacy, explicit);
}

pub fn minimum_processors(available: usize) -> usize {
    available.min(2)
}

impl Preferences {
    pub fn effective_delay_seconds(&self) -> u32 {
        if AFFINITY_DELAYS.contains(&self.affinity_delay_seconds) { self.affinity_delay_seconds } else { DEFAULT_AFFINITY_DELAY }
    }

    pub fn effective_count(&self, available: usize) -> usize {
        if available == 0 { return 0; }
        match self.affinity_mode {
            AffinityMode::Auto => available.min(8),
            AffinityMode::Manual => self.manual_processors.clamp(minimum_processors(available), available),
            AffinityMode::All => available,
        }
    }
}

fn path() -> Result<std::path::PathBuf, String> {
    setup::app_data_dir().map(|d| d.join("blacklistfix-preferences.json"))
        .ok_or_else(|| "Application data folder unavailable".to_owned())
}

pub fn load() -> Result<Preferences, String> {
    match std::fs::read_to_string(path()?) {
        Ok(data) => serde_json::from_str(&data).map_err(|e| e.to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Preferences::default()),
        Err(e) => Err(e.to_string()),
    }
}

pub fn set(id: &str, on: bool) -> Result<(), String> {
    let mut prefs = load()?;
    match id {
        "blacklistfix:affinity" => prefs.affinity = on,
        "blacklistfix:borderless" => prefs.borderless = on,
        _ => return Err("Unknown BlacklistFix option".into()),
    }
    save(&prefs)
}

pub fn set_mode(index: usize) -> Result<(), String> {
    let mode = AffinityMode::OPTIONS.get(index).ok_or("Unknown affinity mode")?.0;
    let mut prefs = load()?;
    if !prefs.affinity { return Err("CPU affinity correction is disabled".into()); }
    prefs.affinity_mode = mode;
    save(&prefs)
}

pub fn set_manual_index(index: usize) -> Result<(), String> {
    let available = available_processors().ok_or("Available processor count unknown")?;
    let count = minimum_processors(available).checked_add(index)
        .filter(|n| *n <= available).ok_or("Processor count out of range")?;
    let mut prefs = load()?;
    if !prefs.affinity || prefs.affinity_mode != AffinityMode::Manual {
        return Err("Manual affinity mode is disabled".into());
    }
    prefs.manual_processors = count;
    save(&prefs)
}

pub fn set_delay_index(index: usize) -> Result<(), String> {
    let seconds = *AFFINITY_DELAYS.get(index).ok_or("Invalid affinity delay")?;
    let mut prefs = load()?;
    if !prefs.affinity { return Err("CPU affinity correction is disabled".into()); }
    prefs.affinity_delay_seconds = seconds;
    save(&prefs)
}

fn save(prefs: &Preferences) -> Result<(), String> {
    let p = path()?;
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let data = serde_json::to_vec_pretty(&prefs).map_err(|e| e.to_string())?;
    std::fs::write(p, data).map_err(|e| e.to_string())
}



// The same external scheduler operation as the tested native BlacklistFix helper.
// No injection, game-file modification or network changes.
#[cfg(target_os = "windows")]
pub fn start_affinity_monitor(game_dir: std::path::PathBuf) {
    affinity_monitor::start(game_dir);
}

#[cfg(any(target_os = "windows", test))]
fn select_affinity_mask(mut available: usize, count: usize) -> usize {
    let mut selected = 0;
    for _ in 0..count {
        if available == 0 { break; }
        let bit = available & available.wrapping_neg();
        selected |= bit;
        available &= !bit;
    }
    selected
}

#[cfg(target_os = "windows")]
mod affinity_monitor {
    use super::{load, select_affinity_mask, Preferences};
    use std::{path::{Path, PathBuf}, sync::atomic::{AtomicBool, Ordering}, time::{Duration, Instant}};
    use std::os::windows::ffi::OsStrExt;

    type Handle = isize;
    const INVALID_HANDLE: Handle = -1;
    const TH32CS_SNAPPROCESS: u32 = 2;
    const PROCESS_QUERY_INFORMATION: u32 = 0x0400;
    const PROCESS_SET_INFORMATION: u32 = 0x0200;
    const SYNCHRONIZE: u32 = 0x0010_0000;
    const WAIT_TIMEOUT: u32 = 258;
    const INTERVAL: Duration = Duration::from_millis(500);
    static RUNNING: AtomicBool = AtomicBool::new(false);

    #[repr(C)]
    struct ProcessEntry {
        size: u32, usage: u32, pid: u32, heap: usize,
        module: u32, threads: u32, parent: u32, priority: i32,
        flags: u32, exe: [u16; 260],
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> Handle;
        fn Process32FirstW(snapshot: Handle, entry: *mut ProcessEntry) -> i32;
        fn Process32NextW(snapshot: Handle, entry: *mut ProcessEntry) -> i32;
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
        fn CloseHandle(handle: Handle) -> i32;
        fn QueryFullProcessImageNameW(process: Handle, flags: u32, path: *mut u16, size: *mut u32) -> i32;
        fn GetProcessAffinityMask(process: Handle, current: *mut usize, system: *mut usize) -> i32;
        fn SetProcessAffinityMask(process: Handle, mask: usize) -> i32;
        fn GetActiveProcessorGroupCount() -> u16;
        fn WaitForSingleObject(handle: Handle, millis: u32) -> u32;
        fn CompareStringOrdinal(a: *const u16, alen: i32, b: *const u16, blen: i32, ignore_case: i32) -> i32;
    }

    struct Owned(Handle);
    impl Drop for Owned {
        fn drop(&mut self) { unsafe { CloseHandle(self.0); } }
    }
    struct MonitorGuard;
    impl Drop for MonitorGuard {
        fn drop(&mut self) { RUNNING.store(false, Ordering::Release); }
    }

    fn same_path(a: &Path, b: &Path) -> bool {
        let a: Vec<u16> = a.as_os_str().encode_wide().collect();
        let b: Vec<u16> = b.as_os_str().encode_wide().collect();
        unsafe { CompareStringOrdinal(a.as_ptr(), a.len() as i32, b.as_ptr(), b.len() as i32, 1) == 2 }
    }

    fn process_path(handle: Handle) -> Option<PathBuf> {
        use std::os::windows::ffi::OsStringExt;
        let mut name = vec![0u16; 32768];
        let mut size = name.len() as u32;
        if unsafe { QueryFullProcessImageNameW(handle, 0, name.as_mut_ptr(), &mut size) } == 0 {
            return None;
        }
        name.truncate(size as usize);
        std::fs::canonicalize(PathBuf::from(std::ffi::OsString::from_wide(&name))).ok()
    }

    fn find_game(paths: &[PathBuf]) -> Option<(u32, Owned)> {
        let raw = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
        if raw == INVALID_HANDLE || raw == 0 { return None; }
        let snapshot = Owned(raw);
        let mut entry: ProcessEntry = unsafe { std::mem::zeroed() };
        entry.size = std::mem::size_of::<ProcessEntry>() as u32;
        let mut present = unsafe { Process32FirstW(snapshot.0, &mut entry) };
        while present != 0 {
            let len = entry.exe.iter().position(|c| *c == 0).unwrap_or(entry.exe.len());
            let exe = String::from_utf16_lossy(&entry.exe[..len]);
            if exe.eq_ignore_ascii_case("Blacklist_game.exe") || exe.eq_ignore_ascii_case("Blacklist_DX11_game.exe") {
                let raw = unsafe { OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_SET_INFORMATION | SYNCHRONIZE, 0, entry.pid) };
                if raw != 0 {
                    let handle = Owned(raw);
                    if process_path(handle.0).is_some_and(|p| paths.iter().any(|expected| same_path(&p, expected))) {
                        return Some((entry.pid, handle));
                    }
                }
            }
            present = unsafe { Process32NextW(snapshot.0, &mut entry) };
        }
        None
    }

    pub(super) fn start(game_dir: PathBuf) {
        let prefs = match load() {
            Ok(p) if p.affinity => p,
            Ok(_) => return,
            Err(e) => { tracing::warn!("BlacklistFix preferences: {e}"); return; }
        };
        if RUNNING.swap(true, Ordering::AcqRel) { return; }
        if let Err(e) = std::thread::Builder::new().name("blacklistfix-affinity".into()).spawn(move || {
            let _guard = MonitorGuard;
            monitor(game_dir, prefs);
        }) {
            RUNNING.store(false, Ordering::Release);
            tracing::warn!("BlacklistFix monitor could not start: {e}");
        }
    }

    fn monitor(game_dir: PathBuf, prefs: Preferences) {
        // The legacy mask API is unambiguous on a single Windows processor group.
        if unsafe { GetActiveProcessorGroupCount() } != 1 {
            tracing::warn!("BlacklistFix: multiple processor groups; affinity left unchanged");
            return;
        }
        let paths: Vec<PathBuf> = setup::game::GameVersion::ALL.iter()
            .filter_map(|v| std::fs::canonicalize(v.full_path(&game_dir)).ok()).collect();
        if paths.is_empty() { return; }
        let deadline = Instant::now() + Duration::from_secs(120);
        let (pid, handle) = loop {
            if let Some(game) = find_game(&paths) { break game; }
            if Instant::now() >= deadline {
                tracing::warn!("BlacklistFix: selected game process not found or access denied");
                return;
            }
            std::thread::sleep(INTERVAL);
        };
        let delay = prefs.effective_delay_seconds();
        tracing::info!("BlacklistFix: affinity monitor started for pid={pid}; first correction after {delay} s");
        // Wait on the exact process handle: an early exit cancels the delay.
        // No affinity read/write is performed during the initial waiting period.
        let wait = unsafe { WaitForSingleObject(handle.0, delay * 1000) };
        if wait != WAIT_TIMEOUT {
            tracing::info!("BlacklistFix: initial wait ended before correction pid={pid}, wait={wait}");
            return;
        }
        tracing::info!("BlacklistFix: initial delay completed pid={pid}; applying selected affinity");
        let mut corrections = 0u32;
        loop {
            let wait = unsafe { WaitForSingleObject(handle.0, 0) };
            if wait != WAIT_TIMEOUT { break; }
            let (mut current, mut system) = (0usize, 0usize);
            if unsafe { GetProcessAffinityMask(handle.0, &mut current, &mut system) } == 0 || system == 0 {
                tracing::warn!("BlacklistFix: cannot query affinity: {}", std::io::Error::last_os_error());
                break;
            }
            let target = select_affinity_mask(system, prefs.effective_count(system.count_ones() as usize));
            if target != 0 && current != target {
                if unsafe { SetProcessAffinityMask(handle.0, target) } == 0 {
                    tracing::warn!("BlacklistFix: cannot apply affinity: {}", std::io::Error::last_os_error());
                    break;
                }
                corrections = corrections.saturating_add(1);
                tracing::info!("BlacklistFix: pid={pid} affinity {current:X} -> {target:X}, correction={corrections}");
            }
            std::thread::sleep(INTERVAL);
        }
        tracing::info!("BlacklistFix: monitor stopped pid={pid}, corrections={corrections}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launcher_renderer_policy_is_targeted_and_overridable() {
        // Intel HD 5500 (Broadwell) and HD 4600 (Haswell).
        for id in [0x1616, 0x0412, 0x0416, 0x0a16, 0x0d26] {
            assert!(legacy_intel_renderer(0x8086, id));
        }
        assert!(!legacy_intel_renderer(0x8086, 0x5916)); // newer Intel HD 620
        assert!(!legacy_intel_renderer(0x10de, 0x1616)); // vendor matters
        assert!(!legacy_intel_renderer(0x1002, 0x1600));
        assert_eq!(choose_launcher_backend(false, None, true), Some("winit-software"));
        assert_eq!(choose_launcher_backend(false, None, false), None);
        assert_eq!(choose_launcher_backend(false, Some("software"), false), Some("winit-software"));
        assert_eq!(choose_launcher_backend(false, Some("opengl"), true), Some("winit-femtovg"));
        assert_eq!(choose_launcher_backend(true, Some("software"), true), None);
        assert_eq!(choose_launcher_backend(true, None, true), None);
    }

    #[test]
    fn graphics_adapter_name_handles_utf16_and_padding() {
        let mut name: Vec<u16> = "  Example  GPU  ".encode_utf16().collect();
        name.extend([0, 65, 66]);
        assert_eq!(adapter_name(&name).as_deref(), Some("Example GPU"));
        assert_eq!(adapter_name(&[0, 65]), None);
        assert_eq!(adapter_name(&[32, 32]), None);
    }

    #[test]
    fn diagnostic_titles_preserve_names_and_addresses() {
        use crate::locale::check_title_dynamic_uk as tr;
        assert_eq!(tr("connection", "Secure connection to test.example works").as_deref(), Some("Захищене з’єднання з test.example встановлено"));
        assert_eq!(tr("account", "Signed in as Example").as_deref(), Some("Виконано вхід під іменем Example"));
        assert_eq!(tr("network", "Playing over \"Test Adapter\"").as_deref(), Some("Використовується мережевий адаптер \"Test Adapter\""));
        assert_eq!(tr("server", "Server test.example").as_deref(), Some("Сервер test.example"));
        assert_eq!(tr("server", "Server updating"), None);
        assert_eq!(tr("other", "Signed in as Example"), None);
    }

    #[test]
    fn ukrainian_relative_time_is_grammatical() {
        use crate::locale::relative_age_uk;
        for (en, uk) in [
            ("just now", "щойно"), ("yesterday", "учора"),
            ("1 minute ago", "1 хвилину тому"), ("2 minutes ago", "2 хвилини тому"),
            ("11 minutes ago", "11 хвилин тому"), ("21 minutes ago", "21 хвилину тому"),
            ("1 hour ago", "1 годину тому"), ("24 hours ago", "24 години тому"),
            ("2 days ago", "2 дні тому"), ("5 days ago", "5 днів тому"),
            ("12 days ago", "12 днів тому"), ("21 days ago", "21 день тому"),
            ("unrecognized", "unrecognized"),
        ] { assert_eq!(relative_age_uk(en), uk); }
    }

    #[test]
    fn processor_model_is_normalized_or_unknown() {
        assert_eq!(clean_processor_model(b"  Intel(R)  Xeon(R) CPU  \0\0").as_deref(), Some("Intel(R) Xeon(R) CPU"));
        assert_eq!(clean_processor_model(b"    \0"), None);
        assert_eq!(clean_processor_model(b"\xff"), None);
        assert_eq!(clean_processor_model(b"CPU\x01"), None);
    }

    #[test]
    fn old_preferences_migrate_without_changing_switches() {
        let p: Preferences = serde_json::from_str(r#"{"affinity":true,"borderless":true}"#).unwrap();
        assert!(p.affinity && p.borderless);
        assert_eq!(p.affinity_mode, AffinityMode::Auto);
        assert_eq!(p.manual_processors, 8);
        assert_eq!(p.effective_delay_seconds(), 60);
    }

    #[test]
    fn defaults_are_opt_in() {
        let p = Preferences::default();
        assert!(!p.affinity && !p.borderless);
        assert_eq!(p.affinity_mode, AffinityMode::Auto);
    }

    #[test]
    fn counts_are_bounded() {
        let mut p = Preferences::default();
        for n in [1, 2, 4, 8, 12, 36, 128] {
            assert_eq!(p.effective_count(n), n.min(8));
        }
        p.affinity_mode = AffinityMode::Manual;
        p.manual_processors = 12;
        assert_eq!(p.effective_count(36), 12);
        assert_eq!(p.effective_count(4), 4);
        assert_eq!(p.effective_count(1), 1);
        p.manual_processors = 0;
        assert_eq!(p.effective_count(36), 2);
        p.affinity_mode = AffinityMode::All;
        assert_eq!(p.effective_count(36), 36);
        assert_eq!(p.effective_count(0), 0);
    }

    #[test]
    fn affinity_masks_use_available_bits_only() {
        assert_eq!(select_affinity_mask(0, 8), 0);
        assert_eq!(select_affinity_mask(0b101101, 2), 0b000101);
        assert_eq!(select_affinity_mask(0b101101, 8), 0b101101);
        assert_eq!(select_affinity_mask(0xFFFFFFFFF, 8), 0xFF);
        assert_eq!(select_affinity_mask(0xFFFFFFFFF, 36), 0xFFFFFFFFF);
    }

    #[test]
    fn affinity_delay_is_bounded_and_migrates() {
        let mut p = Preferences::default();
        assert_eq!(p.effective_delay_seconds(), 60);
        for seconds in AFFINITY_DELAYS {
            p.affinity_delay_seconds = seconds;
            assert_eq!(p.effective_delay_seconds(), seconds);
        }
        p.affinity_delay_seconds = u32::MAX;
        assert_eq!(p.effective_delay_seconds(), 60);
    }

    #[test]
    fn preferences_round_trip() {
        let p = Preferences { affinity: true, borderless: false, affinity_mode: AffinityMode::Manual, manual_processors: 16, affinity_delay_seconds: 75 };
        let restored: Preferences = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert!(restored.affinity && !restored.borderless);
        assert_eq!(restored.affinity_mode, AffinityMode::Manual);
        assert_eq!(restored.manual_processors, 16);
        assert_eq!(restored.effective_delay_seconds(), 75);
    }
}
