  use std::{io::{BufWriter, Write}, sync::{Mutex, OnceLock}, time::{Duration, Instant}};

struct Capture { out: BufWriter<std::fs::File>, began: Instant, unix_ms: u128, flushed: Instant, drawn: u64 }
static CAPTURE: OnceLock<Option<Mutex<Capture>>> = OnceLock::new();

pub(crate) fn presented(us: u32, total_draws: u64) {
    let capture=CAPTURE.get_or_init(|| {
        let path=std::env::var_os("VALPROJECT_BENCHMARK_CSV").filter(|p|!p.is_empty())?;
        let path=std::path::PathBuf::from(path);
        if !path.is_absolute() { tracing::warn!("benchmark: capture path must be absolute"); return None; }
        let mut out=BufWriter::with_capacity(64*1024,std::fs::File::create(path).map_err(|e|tracing::warn!(%e,"benchmark: capture unavailable")).ok()?);
        out.write_all(b"elapsed_ms,unix_ms,frame_us,draws\n").and_then(|_|out.flush()).ok()?;
        let now=Instant::now();let unix_ms=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis();
        Some(Mutex::new(Capture{out,began:now,unix_ms,flushed:now,drawn:total_draws}))
    });
    let Some(capture)=capture else{return};
    let mut capture=capture.lock().unwrap_or_else(|e|e.into_inner());
    let draws=total_draws.saturating_sub(capture.drawn);capture.drawn=total_draws;
    let elapsed=capture.began.elapsed().as_millis();
    let unix_ms=capture.unix_ms+elapsed;
    if let Err(e)=writeln!(capture.out,"{elapsed},{unix_ms},{us},{draws}") { tracing::warn!(%e,"benchmark: frame capture write failed"); }
    if capture.flushed.elapsed()>=Duration::from_secs(1) { let _=capture.out.flush();capture.flushed=Instant::now(); }
}
