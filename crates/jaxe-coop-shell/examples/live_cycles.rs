     fn main() {
    tracing_subscriber_lite();
    let cycles: u32 = std::env::args().nth(1).and_then(|n| n.parse().ok()).unwrap_or(50);
    jaxe_coop_shell::start();
    assert!(jaxe_coop_shell::live(), "not live: set JAXE_COOP=standby JAXE_COOP_LIVE=on JAXE_COOP_DLL");
    let mut buf = vec![0u8; 64 * 1024];
    let started = std::time::Instant::now();
    let mut unloaded = 0;
    for n in 0..cycles {
        let len = unsafe { jaxe_coop_shell::status_into(buf.as_mut_ptr(), buf.len()) };
        assert!(len > 0, "cycle {n}: no status");
        assert!(jaxe_coop_shell::reload_now(), "cycle {n}: not loaded again");
        let before = std::env::temp_dir().join("jaxe-coop-live").join(format!("jaxe_coop_live-{}-{n}.dll", std::process::id()));
        if std::fs::remove_file(&before).is_ok() {
            unloaded += 1;
        }
    }
    println!("{unloaded} of {cycles} copies unloaded for good");
    let usual = std::env::var("JAXE_COOP_DLL").expect("JAXE_COOP_DLL");
    let other = std::env::temp_dir().join("live_cycles_other.dll");
    std::fs::copy(&usual, &other).expect("a copy of the DLL");
    assert!(jaxe_coop_shell::reload_now_from(&other.display().to_string()), "not loaded from the other path");
    let said = jaxe_coop_shell::loaded_now();
    assert!(said.contains("live_cycles_other.dll") && said.contains("by harness"), "{said}");
    println!("{said}");
    assert!(!jaxe_coop_shell::reload_now_from("C:/nowhere/jaxe_coop_live.dll"), "a missing DLL loaded");
    let len = unsafe { jaxe_coop_shell::status_into(buf.as_mut_ptr(), buf.len()) };
    println!(
        "{cycles} reloads in {:.1} s; status after: {}",
        started.elapsed().as_secs_f32(),
        String::from_utf8_lossy(&buf[..len.min(buf.len()).min(200)])
    );
}

 fn tracing_subscriber_lite() {
    struct Err;
    impl tracing::Subscriber for Err {
        fn enabled(&self, m: &tracing::Metadata<'_>) -> bool {
            *m.level() <= tracing::Level::INFO
        }
        fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id {
            tracing::span::Id::from_u64(1)
        }
        fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}
        fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
        fn event(&self, e: &tracing::Event<'_>) {
            struct V(String);
            impl tracing::field::Visit for V {
                fn record_debug(&mut self, f: &tracing::field::Field, v: &dyn std::fmt::Debug) {
                    use std::fmt::Write as _;
                    let _ = write!(self.0, " {}={v:?}", f.name());
                }
            }
            let mut v = V(String::new());
            e.record(&mut v);
            eprintln!("{} {}{}", e.metadata().level(), e.metadata().target(), v.0);
        }
        fn enter(&self, _: &tracing::span::Id) {}
        fn exit(&self, _: &tracing::span::Id) {}
        fn max_level_hint(&self) -> Option<tracing::level_filters::LevelFilter> {
            Some(tracing::level_filters::LevelFilter::INFO)
        }
    }
    let _ = tracing::subscriber::set_global_default(Err);
}
