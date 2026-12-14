   use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

const FILE: &str = "valproject-warm-graphics-v1.txt";
const TAG: &str = "VPWARM1";
const MAX_RECORDS: usize = 4096;
const MAX_RETAINED: usize = 2048;
const MAX_BYTES: u64 = 512 * 1024;
const GIB: u64 = 1024 * 1024 * 1024;
const MAX_WAIT_US: u64 = 600_000_000;

struct Plan {
    prior: HashMap<String, u64>,
    selected: HashSet<String>,
}
static PLAN: OnceLock<Plan> = OnceLock::new();
static OBSERVED: Mutex<Option<Observations>> = Mutex::new(None);
static GENERATION: AtomicU64 = AtomicU64::new(0);
static SAVED: AtomicU64 = AtomicU64::new(0);
static RESIDENT_HITS: AtomicU64 = AtomicU64::new(0);
static FIRST_USE_WAIT_US: AtomicU64 = AtomicU64::new(0);

#[derive(Default)]
struct Observations {
    keys: HashMap<String, u64>,
    costs: BTreeSet<(u64, String)>,
}

impl Observations {
         fn insert(&mut self, key: &str, cost: u64) -> bool {
        if let Some(&old) = self.keys.get(key) {
            if old >= cost {
                return false;
            }
            self.costs.remove(&(old, key.to_owned()));
        } else if self.keys.len() >= MAX_RECORDS {
            if self
                .costs
                .first()
                .is_none_or(|(minimum, _)| cost <= *minimum)
            {
                return false;
            }
            if let Some((_, old)) = self.costs.pop_first() {
                self.keys.remove(&old);
            }
        }
        self.keys.insert(key.to_owned(), cost);
        self.costs.insert((cost, key.to_owned()));
        true
    }
}

fn valid_key(key: &str) -> bool {
    key.len() == 32 && key.bytes().all(|b| b.is_ascii_hexdigit())
}

   fn budget(available: Option<u64>, requested: Option<&str>) -> usize {
    let automatic = match available {
        Some(bytes) if bytes >= 8 * GIB => 256,
        _ => 0,
    };
    let wanted = requested
        .and_then(|s| s.trim().parse::<usize>().ok())
        .unwrap_or(automatic)
        .min(MAX_RETAINED);
    let memory_limit =
        available.map_or(0, |bytes| bytes.saturating_sub(6 * GIB) / (2 * 1024 * 1024));
    wanted.min(memory_limit.min(MAX_RETAINED as u64) as usize)
}

fn decode(text: &str) -> Option<HashMap<String, u64>> {
    let (header, body) = text.split_once('\n')?;
    let expected = format!("{TAG} {}", blake3::hash(body.as_bytes()).to_hex());
    if header != expected {
        return None;
    }
    let mut keys = HashMap::new();
    for (i, line) in body.lines().enumerate() {
        if i >= MAX_RECORDS {
            return None;
        }
        let (cost, key) = line.split_once(' ')?;
        let cost = cost.parse::<u64>().ok()?;
        if !valid_key(key) || cost > MAX_WAIT_US {
            return None;
        }
        keys.entry(key.to_ascii_lowercase())
            .and_modify(|v: &mut u64| *v = (*v).max(cost))
            .or_insert(cost);
    }
    Some(keys)
}

fn read(path: &Path) -> HashMap<String, u64> {
    use std::io::Read;
    let read = || -> Option<HashMap<String, u64>> {
        let file = std::fs::File::open(path).ok()?;
        if file.metadata().ok()?.len() > MAX_BYTES {
            return None;
        }
        let mut bytes = Vec::new();
        file.take(MAX_BYTES + 1).read_to_end(&mut bytes).ok()?;
        if bytes.len() as u64 > MAX_BYTES {
            return None;
        }
        decode(std::str::from_utf8(&bytes).ok()?)
    };
    read().unwrap_or_default()
}

fn previous(dir: &Path) -> (HashMap<String, u64>, &'static str) {
    let profile = read(&dir.join(FILE));
    if !profile.is_empty() {
        return (profile, "first-use profile");
    }
    use std::io::Read;
    let mut keys = HashMap::new();
    if let Ok(file) = std::fs::File::open(dir.join("quad-pipelines.txt")) {
        let mut bytes = Vec::new();
        if file.take(MAX_BYTES + 1).read_to_end(&mut bytes).is_ok()
            && bytes.len() as u64 <= MAX_BYTES
            && let Ok(body) = std::str::from_utf8(&bytes)
        {
            for key in body
                .lines()
                .filter(|key| valid_key(key))
                .take(MAX_RECORDS / 2)
            {
                let key = key.to_ascii_lowercase();
                keys.insert(super::make::quad_key(&key), 1);
                keys.insert(key, 1);
            }
        }
    }
    (keys, "previously used LOD graphics")
}

fn ranked(keys: &HashMap<String, u64>, limit: usize) -> Vec<(String, u64)> {
    let mut ranked: Vec<_> = keys
        .iter()
        .map(|(key, &cost)| (key.clone(), cost))
        .collect();
    ranked.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    ranked.truncate(limit);
    ranked
}

fn write(path: &Path, keys: &HashMap<String, u64>) -> std::io::Result<()> {
    let body: String = ranked(keys, MAX_RECORDS)
        .iter()
        .map(|(key, cost)| format!("{cost} {key}\n"))
        .collect();
    let text = format!("{TAG} {}\n{body}", blake3::hash(body.as_bytes()).to_hex());
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let result = std::fs::write(&temporary, text).and_then(|()| std::fs::rename(&temporary, path));
    if result.is_err() {
        let _ = std::fs::remove_file(temporary);
    }
    result
}

fn plan() -> &'static Plan {
    PLAN.get_or_init(|| {
        let (prior, source) = super::blobs::dir().map(|dir| previous(dir)).unwrap_or_default();
        let available = crate::host::available_physical_ram();
        let limit = budget(available, std::env::var("JAXE_GRAPHICS_WARM").ok().as_deref());
        let selected = ranked(&prior, limit).into_iter().map(|(key, _)| key).collect::<HashSet<_>>();
        tracing::info!(observed = prior.len(), retained_limit = limit, selected = selected.len(), source,
            available_mb = available.map(|bytes| bytes / 1024 / 1024),
            "ValProject pipelines: bounded resident graphics warm-up (JAXE_GRAPHICS_WARM=0 disables)");
        Plan { prior, selected }
    })
}

pub(super) fn retain(key: &str) -> bool {
    if super::blobs::dir().is_none() {
        return false;
    }
    plan().selected.contains(key)
        && crate::host::available_physical_ram().is_some_and(|bytes| bytes > 4 * GIB)
}

 pub(super) fn note(key: &str, wait: Duration, resident: bool) {
    if super::blobs::dir().is_none() {
        return;
    }
    let observed = wait.as_micros().min(u128::from(MAX_WAIT_US)) as u64;
    let cost = observed.max(plan().prior.get(key).copied().unwrap_or(0));
    if resident {
        RESIDENT_HITS.fetch_add(1, Relaxed);
    }
    FIRST_USE_WAIT_US.fetch_add(observed, Relaxed);
    let mut held = OBSERVED.lock().unwrap_or_else(|e| e.into_inner());
    if held
        .get_or_insert_with(Observations::default)
        .insert(key, cost)
    {
        GENERATION.fetch_add(1, Relaxed);
    }
}

pub(super) fn dirty() -> bool {
    GENERATION.load(Relaxed) != SAVED.load(Relaxed)
}

 pub(super) fn save() {
    static WRITING: Mutex<()> = Mutex::new(());
    let _writer = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let generation = GENERATION.load(Relaxed);
    if generation == SAVED.load(Relaxed) {
        return;
    }
    let Some(dir) = super::blobs::dir() else {
        return;
    };
    let keys = OBSERVED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map(|samples| samples.keys.clone())
        .unwrap_or_default();
    if keys.is_empty() {
        return;
    }  
    match write(&dir.join(FILE), &keys) {
        Ok(()) => {
            SAVED.store(generation, Relaxed);
            tracing::info!(
                observed = keys.len(),
                resident_first_uses = RESIDENT_HITS.load(Relaxed),
                first_use_wait_ms = FIRST_USE_WAIT_US.load(Relaxed) / 1000,
                "ValProject pipelines: first-use graphics profile saved for the next launch"
            );
        }
        Err(error) => {
            tracing::warn!(%error, "ValProject pipelines: graphics warm-up profile not saved")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_observations_keep_the_costliest_without_stale_ranks() {
        let mut samples = Observations::default();
        for i in 0..MAX_RECORDS {
            assert!(samples.insert(&format!("{i:032x}"), i as u64));
        }
        let first = format!("{:032x}", 0);
        assert!(samples.insert(&first, 99999));
        assert!(!samples.insert(&first, 1));
        assert!(!samples.insert(&"f".repeat(32), 0));
        assert!(samples.insert(&"f".repeat(32), 90000));
        assert_eq!(samples.keys.len(), MAX_RECORDS);
        assert_eq!(samples.costs.len(), MAX_RECORDS);
        assert!(samples.keys.contains_key(&first));
        assert!(!samples.keys.contains_key(&format!("{:032x}", 1)));
    }

    #[test]
    fn limits_memory_and_respects_disable() {
        assert_eq!(budget(Some(16 * GIB), None), 256);
        assert_eq!(budget(Some(7 * GIB), None), 0);
        assert_eq!(budget(None, Some("512")), 0);
        assert_eq!(budget(Some(16 * GIB), Some("0")), 0);
        assert_eq!(budget(Some(16 * GIB), Some("999999")), MAX_RETAINED);
        assert_eq!(budget(Some(6 * GIB + 4 * 1024 * 1024), Some("512")), 2);
    }

    #[test]
    fn ranks_slow_first_uses_and_caps_count() {
        let keys = HashMap::from([
            ("a".repeat(32), 50),
            ("b".repeat(32), 500),
            ("c".repeat(32), 5),
        ]);
        assert_eq!(
            ranked(&keys, 2),
            vec![("b".repeat(32), 500), ("a".repeat(32), 50)]
        );
        assert!(ranked(&keys, 0).is_empty());
    }

    #[test]
    fn rejects_damaged_and_unbounded_profiles() {
        assert!(decode("invalid").is_none());
        let wrap = |body: &str| format!("{TAG} {}\n{body}", blake3::hash(body.as_bytes()).to_hex());
        assert!(decode(&wrap("12 ../../file\n")).is_none());
        assert!(decode(&wrap(&format!("{} {}\n", MAX_WAIT_US + 1, "a".repeat(32)))).is_none());
        assert!(
            decode(&wrap(
                &format!("1 {}\n", "a".repeat(32)).repeat(MAX_RECORDS + 1)
            ))
            .is_none()
        );
        let valid = wrap(&format!("1 {}\n", "a".repeat(32)));
        assert_eq!(decode(&valid).unwrap().len(), 1);
        assert!(decode(&(valid + "garbage")).is_none());
    }

    #[test]
    fn atomically_replaces_an_existing_complete_profile() {
        let folder =
            std::env::temp_dir().join(format!("valproject-warm-test-{}", std::process::id()));
        assert!(!folder.exists());
        std::fs::create_dir(&folder).unwrap();
        let file = folder.join(FILE);
        let first = HashMap::from([("a".repeat(32), 42)]);
        write(&file, &first).unwrap();
        assert_eq!(read(&file), first);
        let second = HashMap::from([("b".repeat(32), 84)]);
        write(&file, &second).unwrap();
        assert_eq!(read(&file), second);
        std::fs::write(&file, "interrupted").unwrap();
        assert!(read(&file).is_empty());
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(folder).unwrap();
    }

    #[test]
    fn upgrades_legacy_used_graphics_then_prefers_actual_first_use_profile() {
        let folder = std::env::temp_dir().join(format!(
            "valproject-legacy-warm-test-{}",
            std::process::id()
        ));
        assert!(!folder.exists());
        std::fs::create_dir(&folder).unwrap();
        let base = "a".repeat(32);
        std::fs::write(
            folder.join("quad-pipelines.txt"),
            format!("{base}\n../../invalid\n"),
        )
        .unwrap();
        let (legacy, source) = previous(&folder);
        assert_eq!(source, "previously used LOD graphics");
        assert_eq!(legacy.len(), 2);
        assert!(legacy.contains_key(&base));
        assert!(legacy.contains_key(&super::super::make::quad_key(&base)));
        let recorded = HashMap::from([("b".repeat(32), 200)]);
        write(&folder.join(FILE), &recorded).unwrap();
        assert_eq!(previous(&folder), (recorded, "first-use profile"));
        std::fs::remove_file(folder.join(FILE)).unwrap();
        std::fs::remove_file(folder.join("quad-pipelines.txt")).unwrap();
        std::fs::remove_dir(folder).unwrap();
    }
}
