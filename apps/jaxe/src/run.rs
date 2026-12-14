use std::path::Path;

use anyhow::{Context, Result};

use crate::{Console, Unimplemented};

pub fn run(
    exe: &Path,
    unimplemented: Unimplemented,
    strict: bool,
    execute: bool,
    console: Console,
    stream_budget: Option<u64>,
    card_budget: Option<u64>,
    title_args: &[String],
) -> Result<()> {
    use std::sync::Arc;
    use jaxe_hle::{HleResolver, HostPolicy};
    use jaxe_loader::{BindReport, UnimplementedPolicy, WithTitleDlls};

    jaxe_hle::modules::lifecycle::wait_for_previous();
    let cfg = jaxe_core::Config::load()?;
    let original = std::fs::read(exe).with_context(|| format!("reading {}", exe.display()))?;
    let prepared = jaxe_loader::prepare(&original)?;
    let hash = prepared.original_hash.to_hex();
    let build = jaxe_game::identify(&hash);
    match build {
        Some(build) => println!("build          {} ({hash})", build.label),
        None => println!("build          unknown ({hash})"),
    }

    let images = cfg.cache_subdir("images")?;
    jaxe_hle::modules::d3d12x::use_shader_cache(cfg.cache_subdir("shaders")?);
    jaxe_hle::modules::d3d12x::shader_replace::open().map_err(anyhow::Error::msg)?;
    jaxe_hle::modules::dstorage::use_cache(cfg.cache_subdir("dstorage")?);
    jaxe_coop_shell::start();
    let image = jaxe_loader::load(&prepared, &images)?;
    if let Some(heartbeat) = jaxe_loader::watchdog_heartbeat(image.base(), &prepared.original_hash) {
        jaxe_hle::modules::d3d12x::feed_watchdog_at(heartbeat);
    }
    drop(prepared);
    drop(original);
    jaxe_hle::runtime::set_main_image(image.base());
    jaxe_hle::runtime::set_image_size(image.base(), image.info().size_of_image as usize);
    jaxe_hle::runtime::set_image_path(image.base(), exe);
    load_ultrawide_mod();
    jaxe_gpu_close_hook();
    jaxe_hle::settings::reset_test_thread();
    #[cfg(windows)]
    if std::env::var("JAXE_SIM_STEP").as_deref() != Ok("title") {
        use jaxe_loader::frame_rate::{Kind, SITES, apply};
        let size = image.info().size_of_image as usize;
        let sim: Vec<_> = SITES.into_iter().filter(|s| s.kind == Kind::SimRate).collect();
        let done = unsafe { apply(image.base(), size, 1000, &sim) };
        println!("game speed     the timers' step follows real time at any frame rate ({:?})", done);
        timers(image.base(), size);
    }
    match unsafe {
        jaxe_loader::callhook::patch_bytes(image.base() + 0x247_af25, &[0x48, 0x3d, 0xff, 0xff, 0x1f, 0x00, 0x76, 0x01, 0xcc], &[0x48, 0x3d, 0xff, 0xff, 0x1f, 0x00, 0x76, 0x01, 0x90])
    } {
        Ok(()) => println!("size check     its int3 is a nop"),
        Err(e) => tracing::debug!("size check not patched: {e}"),
    }
    jaxe_hle::modules::kernel::set_title_args(exe, title_args);
    println!(
        "mapped at      {:#x} (preferred {:#x})",
        image.base(),
        image.info().image_base
    );
    let resolver = HleResolver::new(if strict {
        HostPolicy::none()
    } else {
        HostPolicy::default()
    });
    let wanted = |dll: &str| title_dll(&resolver.host, dll);
    let title_dir = exe.parent().unwrap_or(Path::new("."));
    let manifest =
        std::fs::read_to_string(title_dir.join("MicrosoftGame.config")).unwrap_or_default();
    let title = jaxe_hle::runtime::Title::from_manifest(&manifest);
    let storage = cfg.data_subdir(&format!("{:08X}/storage", title.id))?;
    println!(
        "title          {:08X}, storage {} ({} MB)",
        title.id,
        storage.display(),
        title.storage_bytes >> 20
    );
    jaxe_hle::modules::files::mount_at('G', title_dir);
    let temp = cfg.data_subdir(&format!("{:08X}/temp", title.id))?;
    jaxe_hle::modules::files::mount_at('T', &temp);
    jaxe_hle::runtime::set_title(jaxe_hle::runtime::Title { storage, ..title });
    jaxe_hle::console::set(match console {
        Console::SeriesX => jaxe_hle::console::Console::SeriesX,
        Console::SeriesS => jaxe_hle::console::Console::SeriesS,
    });
    println!("console        {}", jaxe_hle::console::current().name());
    jaxe_hle::cardmem::ask(card_budget.map(|mb| mb << 20));
    let dlls = jaxe_loader::load_title_dlls(image.info(), title_dir, &images, &wanted)?;
    for (name, dll) in &dlls {
        println!("title dll      {name} at {:#x}", dll.base());
        jaxe_hle::runtime::set_image_path(dll.base(), &title_dir.join(name));
    }

    let policy = match unimplemented {
        Unimplemented::Trap => UnimplementedPolicy::Trap,
        Unimplemented::Zero => UnimplementedPolicy::ReturnZero,
    };
    let with_dlls = WithTitleDlls {
        inner: &resolver,
        dlls: &dlls,
    };
    let show = |name: &str, report: BindReport| {
        println!(
            "bound          {name}: {} hle, {} host, {} title, {} missing",
            report.hle,
            report.host,
            report.title,
            report.missing.len()
        );
        for m in &report.missing {
            println!("  missing      {}!{}", m.dll, m.symbol);
        }
    };
    for (name, dll) in &dlls {
        show(name, dll.bind_imports(&with_dlls, policy)?);
    }
    let exe_name = exe.file_name().unwrap_or_default().to_string_lossy();
    show(&exe_name, image.bind_imports(&with_dlls, policy)?);
    if !execute {
        println!("not executing (pass --execute to start the title)");
        return Ok(());
    }
    {
        let prompts_env = std::env::var("JAXE_PROMPTS").ok();
        let env_lc = prompts_env.as_deref().map(|s| s.trim().to_ascii_lowercase());
        let style = match env_lc.as_deref() {
            Some("xbox") => None,
            Some("playstation" | "ps" | "dualsense") => Some(jaxe_game::prompts::Style::PlayStation),
            Some("keys" | "keycaps" | "keyboard" | "kb") => Some(jaxe_game::prompts::Style::KeyCaps),
            _ if jaxe_hle::modules::gameinput::want_key_prompts() => Some(jaxe_game::prompts::Style::KeyCaps),
            _ if jaxe_hle::modules::gameinput::playstation_pad_present() => {
                Some(jaxe_game::prompts::Style::PlayStation)
            }
            _ => None,
        };
        if style == Some(jaxe_game::prompts::Style::KeyCaps) {
            jaxe_game::prompts::use_bound_keys(jaxe_hle::modules::gameinput::prompt_keys());
            jaxe_game::prompts::use_driving_keys(jaxe_hle::modules::gameinput::prompt_keys_driving());
            jaxe_game::prompts::use_printed_letters(jaxe_hle::modules::gameinput::printed_letters());
        }
        if let Some(style) = style {
            let label = match style {
                jaxe_game::prompts::Style::PlayStation => "PlayStation symbols",
                jaxe_game::prompts::Style::KeyCaps => "Keyboard key caps",
            };
            if let Some(b) = build {
                match unsafe { jaxe_game::prompts::hook::install(&image, b.key_prompts, style) } {
                    Ok(()) => {
                        println!("prompts        {label}: hook placed");
                        if style == jaxe_game::prompts::Style::KeyCaps {
                            unsafe { jaxe_hle::iconswap::install(image.base()) };
                        }
                    }
                    Err(refused) => println!("prompts        {label}: {refused}"),
                }
            }
        }
        jaxe_hle::modules::gameinput::install_dualsense_triggers();
    }
    struct PadReleaseGuard;
    impl Drop for PadReleaseGuard {
        fn drop(&mut self) {
            jaxe_hle::modules::gameinput::shutdown();
        }
    }
    let _pad_release = PadReleaseGuard;
    jaxe_hle::modules::placement::start();
    jaxe_hle::screenfx::from_env();
    unsafe { jaxe_hle::screenfx::install(&hash, image.base()) };
    jaxe_hle::settings::load(jaxe_hle::runtime::title().settings_file());
    if let Some(res) = jaxe_hle::settings::requested_resolution() {
        crate::hooks::ui_pool_for_resolution(
            &hash,
            image.base(),
            matches!(console, Console::SeriesS),
            res,
        );
    }
    jaxe_loader::report_crashes();
    jaxe_loader::log_crashes_to(temp.with_file_name("crashes.log"));
    jaxe_hle::modules::kernel::report_host_aborts();
    jaxe_hle::runtime::use_console_timers();
    jaxe_hle::modules::d3d12x::stacks_at_stall(jaxe_loader::dump_stacks);
    #[cfg(feature = "diagnostics")]
    diagnostics();
    crate::subrender::recording_threads(&hash, image.base());
    bvh_builder(&image, &hash)?;
    crate::hooks::constant_uploads(&hash, image.base());
    crate::hooks::capacities(&hash, image.base());
    crate::hooks::range_allocator(&hash, image.base());
    crate::pieces::install(&hash, image.base()).map_err(anyhow::Error::msg)?;
    crate::hooks::stream_pager(&hash, image.base(), stream_budget.map(|mb| mb << 20)).map_err(anyhow::Error::msg)?;
    crate::mips::install(&hash, image.base()).map_err(anyhow::Error::msg)?;
    crate::hooks::streamed_final(&hash, image.base());
    crate::hooks::render_phases(&hash, image.base());
    crate::hooks::render_phases_create(&hash, image.base());
    crate::hooks::reflex(&hash, image.base());
    crate::hooks::global_tables(&hash, image.base());
    crate::hooks::descriptor_tables(&hash, image.base());
    crate::hooks::wcheap_final(&hash, image.base());
    dlss(&hash, &image)?;
    crate::hooks::view_pool_free(&hash, image.base());
    crate::hooks::stream_band_choice(&hash, image.base());
    crate::hooks::settings(&hash, image.base());
    crate::hooks::first_person(&hash, image.base());
    crate::hooks::camera_turn_limit(&hash, image.base());
    crate::hooks::rain_height_range(&hash, image.base());
    crate::weather::install(&hash, image.base());
    crate::copyback::install(&hash, image.base()).map_err(anyhow::Error::msg)?;
    #[cfg(feature = "diagnostics")]
    crate::hooks::mip_counts(&hash, image.base());
    #[cfg(feature = "diagnostics")]
    crate::hooks::speech(&hash, image.base());
    crate::hooks::video_planes(&hash, image.base());
    crate::heap_events::heap_events(&hash, image.base());
    let late = LateDlls {
        host: resolver.host.clone(),
        title_dir: title_dir.to_owned(),
        cache_dir: images,
        policy,
        mapped: std::sync::Mutex::new(dlls.clone()),
        lock: LoaderLock::default(),
    };
    jaxe_hle::runtime::set_title_dll_loader(Box::new(move |file| {
        late.load(file, show).map_err(|e| format!("{e:#}"))
    }));
    unsafe { jaxe_hle::mousehook::install(image.base()) };
    unsafe { jaxe_hle::joinwake::install(&hash, image.base()) };
    jaxe_coop_shell::title_mapped(image.base(), &hash);
    if let Err(error)=unsafe { crate::session_control::install(image.base(),image.info().size_of_image as usize,&hash) } {
        tracing::warn!(%error,"ValProject: save-and-close unavailable");
    }
    let main = unsafe { Arc::new(image).spawn_main(dlls, jaxe_hle::modules::placement::title_thread)? };
    let code = main
        .join()
        .map_err(|_| anyhow::anyhow!("title main thread panicked"))??;
    println!("title exited with {code}");
    Ok(())
}

       fn bvh_builder(image: &jaxe_loader::LoadedImage, hash: &str) -> Result<()> {
    use jaxe_hle::bvh;
    const DLL: &str = "xboxbvhbuilder";
    const PREBUILD: &str = "?GetRaytracingAccelerationStructurePrebuildInfo@XboxBvhBuilder@@";
    let imports = [
        (PREBUILD, bvh::prebuild as *const () as usize),
        ("?BuildRaytracingAccelerationStructureBatched2X@XboxBvhBuilder@@", bvh::build as *const () as usize),
        ("?RehydrateRaytracingAccelerationStructureBatched2X@XboxBvhBuilder@@", bvh::rehydrate as *const () as usize),
        ("?CopyRaytracingAccelerationStructure@XboxBvhBuilder@@", bvh::copy as *const () as usize),
    ];
    let bound = |symbol: &str| image.bound_import(DLL, symbol).is_some_and(|(_, at)| at != 0);
    if let Some((missing, _)) = imports.iter().find(|(symbol, _)| !bound(symbol)) {
        tracing::warn!("hook: none for the ray-tracing structure builder: no bound import {missing}");
        return Ok(());
    }
    if !crate::hooks::bvh_memory(hash, image.base()) {
        tracing::warn!("hook: none for the ray-tracing structure builder: its structure memory's functions are not detoured");
        return Ok(());
    }
    let mut console_prebuild = 0;
    for (symbol, entry) in imports {
        let original = image.hook_import(DLL, symbol, entry)?;
        if symbol == PREBUILD {
            console_prebuild = original.unwrap_or(0);
        }
        tracing::debug!("hook: {symbol} (host ray tracing)");
    }
    bvh::now_hooked(console_prebuild);
    Ok(())
}

      fn dlss(hash: &str, image: &jaxe_loader::LoadedImage) -> Result<()> {
    use jaxe_hle::dlss;
    if !dlss::wanted() {
        return Ok(());
    }
    let not_used = |why: &str| {
        println!("dlss           not used: {why}");
        dlss::not_used(why);
    };
    const DLL: &str = "amd_fidelityfx_loader_xbox";
    let Some(mode) = jaxe_game::hooks::hooks(hash).and_then(|h| h.upscaler_mode) else {
        not_used("no hooks for this build (the upscaler's pick)");
        return Ok(());
    };
    let imports = [
        ("ffxCreateContext", dlss::create_context as *const () as usize),
        ("ffxDestroyContext", dlss::destroy_context as *const () as usize),
        ("ffxDispatch", dlss::dispatch as *const () as usize),
        ("ffxQuery", dlss::query as *const () as usize),
    ];
    if let Some((missing, _)) = imports.iter().find(|(symbol, _)| image.bound_import(DLL, symbol).is_none()) {
        not_used(&format!("no import {missing}"));
        return Ok(());
    }
    let mut ready = false;
    for (upscaler, name, prepared) in [(dlss::DLSS, "DLSS", dlss::prepare()), (dlss::FSR, "FSR", jaxe_hle::fsr::prepare()), (dlss::XESS, "XeSS", jaxe_hle::xess::prepare())] {
        match prepared {
            Ok(line) => {
                println!("dlss           {name}: {line}");
                ready = true;
            }
            Err(why) => {
                println!("dlss           {name} not there: {why}");
                dlss::missing(upscaler, &why);
            }
        }
    }
    if !ready {
        not_used("neither DLSS nor FSR is there");
        return Ok(());
    }
    for (symbol, entry) in imports {
        image.hook_import(DLL, symbol, entry)?;
        tracing::debug!("hook: {symbol} (JAXE_UPSCALER)");
    }
    if crate::hooks::upscaler_mode(image.base(), &mode) {
        crate::hooks::camera_source(hash, image.base());
        for line in jaxe_hle::dlssfg::prepare() {
            println!("dlss           {line}");
        }
    }
    Ok(())
}

 #[cfg(feature = "diagnostics")]
fn diagnostics() {
    jaxe_loader::dump_stacks_on_schedule();
    jaxe_hle::modules::audio::timing_probe();
}

 fn title_dll(host: &jaxe_hle::HostPolicy, dll: &str) -> bool {
    !host.allows(dll) && !jaxe_hle::registry().iter().any(|m| m.serves(dll))
}

  struct LateDlls {
    host: jaxe_hle::HostPolicy,
    title_dir: std::path::PathBuf,
    cache_dir: std::path::PathBuf,
    policy: jaxe_loader::UnimplementedPolicy,
         mapped: std::sync::Mutex<Vec<(String, jaxe_loader::LoadedImage)>>,
    lock: LoaderLock,
}

impl LateDlls {
                        fn load(
        &self,
        file: &str,
        show: impl Fn(&str, jaxe_loader::BindReport),
    ) -> Result<Option<usize>> {
        use jaxe_hle::runtime::{forget_image, image_named, set_image_path};
        self.lock.hold(|| {
            if let Some(base) = image_named(file) {
                return Ok(Some(base));
            }
            let new = {
                let mut mapped = self.mapped.lock().unwrap_or_else(|e| e.into_inner());
                let wanted = |dll: &str| title_dll(&self.host, dll) && image_named(dll).is_none();
                let new = jaxe_loader::load_title_dll(
                    file,
                    &self.title_dir,
                    &self.cache_dir,
                    &wanted,
                )?;
                let hle = jaxe_hle::HleResolver::new(self.host.clone());
                let old = jaxe_loader::WithTitleDlls {
                    inner: &hle,
                    dlls: &mapped,
                };
                let resolver = jaxe_loader::WithTitleDlls {
                    inner: &old,
                    dlls: &new,
                };
                for (name, dll) in &new {
                    println!(
                        "title dll      {name} at {:#x} (loaded by the title)",
                        dll.base()
                    );
                    show(name, dll.bind_imports(&resolver, self.policy)?);
                    set_image_path(dll.base(), &self.title_dir.join(name));
                }
                mapped.extend(new.iter().cloned());
                new
            };
            let failed = new.iter().enumerate().find_map(|(i, (name, dll))| {
                let attached = unsafe { dll.attach() };
                attached
                    .err()
                    .map(|e| (i, e.context(format!("attaching {name}"))))
            });
            let Some((i, error)) = failed else {
                return Ok(new.last().map(|(_, dll)| dll.base()));
            };
            let bases: Vec<_> = new.iter().map(|(_, d)| d.base()).collect();
            self.mapped
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .retain(|(_, d)| !bases.contains(&d.base()));
            for (_, done) in new[..=i].iter().rev() {
                unsafe { done.detach() };
            }
            for (_, dll) in new {
                forget_image(dll.base());
                unsafe { dll.unload() };
            }
            Err(error)
        })
    }
}

  #[derive(Default)]
struct LoaderLock {
    owner: std::sync::Mutex<(Option<std::thread::ThreadId>, usize)>,
    free: std::sync::Condvar,
}

impl LoaderLock {
    fn hold<T>(&self, f: impl FnOnce() -> T) -> T {
        let me = std::thread::current().id();
        let lock = || self.owner.lock().unwrap_or_else(|e| e.into_inner());
        {
            let mut owner = lock();
            while owner.0.is_some_and(|o| o != me) {
                owner = self.free.wait(owner).unwrap_or_else(|e| e.into_inner());
            }
            *owner = (Some(me), owner.1 + 1);
        }
        let result = f();
        let mut owner = lock();
        owner.1 -= 1;
        if owner.1 == 0 {
            owner.0 = None;
            self.free.notify_one();
        }
        result
    }
}

     fn load_ultrawide_mod() {
    let Some(path) = std::env::var_os("JAXE_ULTRAWIDE_DLL").filter(|p| !p.is_empty()) else {
        return;
    };
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn LoadLibraryW(name: *const u16) -> *mut std::ffi::c_void;
        }
        let wide: Vec<u16> = std::path::Path::new(&path).as_os_str().encode_wide().chain([0]).collect();
        let module = unsafe { LoadLibraryW(wide.as_ptr()) };
        if module.is_null() {
            tracing::warn!(path = %std::path::Path::new(&path).display(), error = %std::io::Error::last_os_error(), "ultrawide mod did not load");
            return;
        }
        tracing::info!(path = %std::path::Path::new(&path).display(), "ultrawide mod loaded");
        std::thread::sleep(std::time::Duration::from_millis(1500));
    }
}

 fn jaxe_gpu_close_hook() {
    jaxe_hle::set_on_close(jaxe_hle::modules::lifecycle::closed_by_user);
    jaxe_hle::set_cursor_wanted(jaxe_hle::modules::lifecycle::cursor_wanted);
}

    #[cfg(windows)]
fn timers(base: usize, size: usize) {
    use jaxe_loader::frame_rate::{FRAME_US, LIMITER_ON, TIMERS};
    if std::env::var("JAXE_TIMER_LOG").ok().as_deref() != Some("1") {
        return;
    }
    if TIMERS.iter().chain([&FRAME_US, &LIMITER_ON]).any(|&rva| rva + 0x14 > size) {
        return;
    }
    std::thread::spawn(move || {
        let start = std::time::Instant::now();
        let u32_at = |rva: usize| {
            unsafe { ((base + rva) as *const u32).read_volatile() }
        };
        loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
            let timers: Vec<String> = TIMERS
                .iter()
                .map(|&t| {
                    let step = f32::from_bits(u32_at(t + 0xc));
                    format!("{} {} {step:.4} {}", u32_at(t), u32_at(t + 4), u32_at(t + 0x10))
                })
                .collect();
            eprintln!(
                "jaxe: the title's timers at {} ms: frame_us {} limiter {} frames {}; timers (time ms, frames, step s, step ms): {}",
                start.elapsed().as_millis(),
                u32_at(FRAME_US),
                u32_at(LIMITER_ON) & 0xff,
                0,
                timers.join(" | ")
            );
        }
    });
}

