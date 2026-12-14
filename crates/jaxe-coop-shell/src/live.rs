 use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use jaxe_coop::entry::Coop;
use jaxe_coop::host::ABI;
use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

 static LOADED: Mutex<Option<usize>> = Mutex::new(None);
  static WHAT: Mutex<Option<What>> = Mutex::new(None);

struct What {
    from: PathBuf,
    hash: u64,
    written: u64,
    at: u64,
    by: String,
    copy: u32,
}

fn unix(t: std::time::SystemTime) -> u64 {
    t.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

 fn utc(secs: u64) -> String {
    let (days, rest) = ((secs / 86_400) as i64, secs % 86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}", rest / 3600, rest / 60 % 60, rest % 60)
}

fn fnv64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

 pub(crate) fn describe() -> String {
    match &*WHAT.lock().unwrap_or_else(|e| e.into_inner()) {
        Some(w) => format!(
            "live: {} hash {:016x} written {} UTC, loaded {} UTC by {} (copy {})",
            w.from.display(),
            w.hash,
            utc(w.written),
            utc(w.at),
            if w.by.is_empty() { "-" } else { &w.by },
            w.copy
        ),
        None => "live: nothing loaded".to_owned(),
    }
}
static COPIES: AtomicU32 = AtomicU32::new(0);

 fn built() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("JAXE_COOP_DLL").filter(|v| !v.is_empty()) {
        return Ok(path.into());
    }
    let exe = std::env::current_exe().map_err(|e| format!("jaxe.exe's path: {e}"))?;
    Ok(exe.with_file_name("jaxe_coop_live.dll"))
}

  fn copies_dir() -> PathBuf {
    let dir = std::env::temp_dir().join("jaxe-coop-live");
    if COPIES.load(Ordering::Relaxed) == 0
        && let Ok(old) = std::fs::read_dir(&dir)
    {
        for entry in old.flatten() {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    let _ = std::fs::create_dir_all(&dir);
    dir
}

  pub(crate) fn load(path: &str, by: &str) -> Result<&'static Coop, String> {
    let built = if path.is_empty() { built()? } else { PathBuf::from(path) };
    if !built.is_file() {
        return Err(format!("{} is not there", built.display()));
    }
    let n = COPIES.fetch_add(1, Ordering::Relaxed);
    let dir = copies_dir();
    let copy = dir.join(format!("jaxe_coop_live-{}-{n}.dll", std::process::id()));
    let bytes = std::fs::read(&built).map_err(|e| format!("reading {}: {e}", built.display()))?;
    std::fs::write(&copy, &bytes).map_err(|e| format!("writing {}: {e}", copy.display()))?;
    let written = std::fs::metadata(&built).and_then(|m| m.modified()).map_or(0, unix);
    let pdb = built.with_extension("pdb");
    if pdb.is_file() {
        let _ = std::fs::copy(&pdb, copy.with_extension("pdb"));
    }
    let wide: Vec<u16> = copy.as_os_str().encode_wide_nul();
    let module = unsafe { LoadLibraryW(wide.as_ptr()) };
    if module.is_null() {
        return Err(format!("LoadLibrary {}: {}", copy.display(), std::io::Error::last_os_error()));
    }
    match entry_of(module) {
        Ok(coop) => {
            *LOADED.lock().unwrap_or_else(|e| e.into_inner()) = Some(module as usize);
            *WHAT.lock().unwrap_or_else(|e| e.into_inner()) =
                Some(What { from: built.clone(), hash: fnv64(&bytes), written, at: unix(std::time::SystemTime::now()), by: by.to_owned(), copy: n });
            tracing::info!(dll = %copy.display(), "coop: live DLL loaded");
            Ok(coop)
        }
        Err(why) => {
            unsafe { FreeLibrary(module) };
            Err(why)
        }
    }
}

fn entry_of(module: HMODULE) -> Result<&'static Coop, String> {
    let abi = unsafe { GetProcAddress(module, c"jaxe_coop_abi".as_ptr().cast()) }.ok_or("no jaxe_coop_abi export")?;
    let entry = unsafe { GetProcAddress(module, c"jaxe_coop_entry".as_ptr().cast()) }.ok_or("no jaxe_coop_entry export")?;
    let abi: extern "C" fn() -> u64 = unsafe { std::mem::transmute(abi) };
    let theirs = abi();
    if theirs != ABI {
        return Err(format!("the DLL is for interface {theirs:#x}, jaxe.exe for {ABI:#x}: restart the game with a matching jaxe.exe"));
    }
    let entry: extern "C" fn() -> *const Coop = unsafe { std::mem::transmute(entry) };
    let coop = entry();
    if coop.is_null() {
        return Err("jaxe_coop_entry gave nothing".into());
    }
    Ok(unsafe { &*coop })
}

 pub(crate) fn unload() {
    if let Some(module) = LOADED.lock().unwrap_or_else(|e| e.into_inner()).take() {
        if unsafe { FreeLibrary(module as HMODULE) } == 0 {
            tracing::warn!("coop: FreeLibrary of the live DLL: {}", std::io::Error::last_os_error());
        }
    }
}

trait WideNul {
    fn encode_wide_nul(&self) -> Vec<u16>;
}

impl WideNul for std::ffi::OsStr {
    fn encode_wide_nul(&self) -> Vec<u16> {
        use std::os::windows::ffi::OsStrExt;
        self.encode_wide().chain(Some(0)).collect()
    }
}
