                                        use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

 const CAP: LevelFilter = if cfg!(feature = "diagnostics") {
    LevelFilter::TRACE
} else {
    LevelFilter::INFO
};

  const DEFAULT: &str = if cfg!(feature = "diagnostics") {
    "info,jaxe=debug"
} else {
    "info"
};

 static ERRORS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static WARNINGS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

 pub fn counts() -> (u64, u64) {
    use std::sync::atomic::Ordering::Relaxed;
    (ERRORS.load(Relaxed), WARNINGS.load(Relaxed))
}

 struct Counter;

impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for Counter {
    fn on_event(&self, event: &tracing::Event<'_>, _ctx: tracing_subscriber::layer::Context<'_, S>) {
        use std::sync::atomic::Ordering::Relaxed;
        match *event.metadata().level() {
            tracing::Level::ERROR => {
                ERRORS.fetch_add(1, Relaxed);
            }
            tracing::Level::WARN => {
                WARNINGS.fetch_add(1, Relaxed);
            }
            _ => {}
        }
    }
}

pub fn init() {
    let asked = std::env::var("JAXE_LOG").or_else(|_| std::env::var("RUST_LOG")).ok();
    let cap = if asked.is_some() { CAP.max(LevelFilter::DEBUG) } else { CAP };
    let filter = asked.and_then(|v| EnvFilter::try_new(v).ok()).unwrap_or_else(|| EnvFilter::new(DEFAULT));
    let _ = tracing_subscriber::registry()
        .with(cap)
        .with(filter)
        .with(Counter)
        .with(
            tracing_subscriber::fmt::layer()
                .with_target(true)
                .with_writer(std::io::stderr),
        )
        .try_init();
}
