   mod advisor;
mod agility;
mod census;
mod copyback;
mod heap_events;
mod hooks;
mod inspect;
mod mips;
mod mods;
mod weather;
#[cfg(windows)]
mod nvprofile;
mod pieces;
mod run;
mod session_control;
mod shader;
mod subrender;
mod translate;
mod ziplogs;

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(
    name = "ValProject.Engine",
    version,
    about = "Run an Xbox Series title natively on Windows"
)]
struct Cli {
         #[arg(long, global = true, value_name = "TAG")]
    lang: Option<String>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
         Inspect {
        file: PathBuf,
                 #[arg(long)]
        imports: bool,
                 #[arg(long)]
        exports: bool,
    },
                   Census {
        paths: Vec<PathBuf>,
                 #[arg(long)]
        strict: bool,
                 #[arg(long)]
        missing: bool,
    },
         LibExports {
        lib: PathBuf,
                 #[arg(long)]
        list: bool,
    },
              ShaderInfo {
        paths: Vec<PathBuf>,
                 #[arg(long)]
        verbose: bool,
                 #[arg(long)]
        disasm: bool,
    },
              Translate {
        paths: Vec<PathBuf>,
                          #[arg(long)]
        validate: bool,
                 #[arg(long)]
        pipelines: bool,
                 #[arg(long)]
        list: bool,
                 #[arg(long)]
        jobs: Option<usize>,
    },
         Run {
        exe: PathBuf,
                 #[arg(long, value_enum, default_value_t = Unimplemented::Trap)]
        unimplemented: Unimplemented,
                 #[arg(long)]
        strict: bool,
                 #[arg(long)]
        execute: bool,
                 #[arg(long, value_enum, default_value_t = Console::SeriesX)]
        console: Console,
                                            #[arg(long, value_name = "MB")]
        stream_budget: Option<u64>,
                                   #[arg(long, value_name = "MB")]
        card_budget: Option<u64>,
                          #[arg(last = true)]
        title_args: Vec<String>,
    },
              Config,
              ZipLogs,
              Precompile,
              #[cfg(windows)]
    NvProfile {
                 #[arg(long, value_name = "MB")]
        mb: Option<u32>,
                 #[arg(long)]
        remove: bool,
                 #[arg(long = "exe", value_name = "EXE")]
        exes: Vec<String>,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Unimplemented {
    Trap,
    Zero,
}

#[derive(Clone, Copy, ValueEnum)]
enum Console {
    SeriesX,
    SeriesS,
}

fn main() -> Result<()> {
    jaxe_core::logging::init();
    jaxe_hle::reserve_low_bank();
    jaxe_tracy::thread_name("jaxe-main");
    jaxe_tracy::wait_for_profiler();
    let cli = Cli::parse();
    jaxe_core::i18n::initialize(cli.lang.as_deref());
    match cli.command {
        Command::Inspect {
            file,
            imports,
            exports,
        } => inspect::run(&file, imports, exports),
        Command::Census {
            paths,
            strict,
            missing,
        } => census::run(paths, strict, missing),
        Command::LibExports { lib, list } => inspect::lib_exports(&lib, list),
        Command::ShaderInfo {
            paths,
            verbose,
            disasm,
        } => shader::run(paths, verbose || disasm, disasm),
        Command::Translate {
            paths,
            validate,
            pipelines,
            list,
            jobs,
        } => {
            if let Some(n) = view_limit_from_env(std::env::var("JAXE_VIEW_LIMIT").ok().as_deref()) {
                jaxe_hle::translate_as_host(n);
            }
            translate::run(paths, validate, pipelines, list, jobs)
        }
        Command::Run {
            exe,
            unimplemented,
            strict,
            execute,
            console,
            stream_budget,
            card_budget,
            title_args,
        } => {
            unsafe { std::env::set_var("JAXE_CONSOLE_SHOWN", match console { Console::SeriesX => "SERIES X", Console::SeriesS => "SERIES S" }) };
            if execute {
                advisor::check();
                mods::load_mfg();
                mods::load_mods();
            }
            run::run(
                &exe,
                unimplemented,
                strict,
                execute,
                console,
                stream_budget,
                card_budget,
                &title_args,
            )
        }
        Command::Config => show_config(),
        Command::ZipLogs => ziplogs::run(),
        Command::Precompile => {
            let cfg = jaxe_core::Config::load()?;
            jaxe_hle::modules::d3d12x::use_shader_cache(cfg.cache_subdir("shaders")?);
            jaxe_hle::modules::d3d12x::shader_replace::open().map_err(anyhow::Error::msg)?;
            let n = jaxe_hle::modules::d3d12x::precompile().map_err(anyhow::Error::msg)?;
            if n == 0 {
                println!("nothing to compile yet: the list of the game's pipelines is made while playing. Play once, then Compile Shaders makes them all ahead.");
                std::process::exit(3);
            }
            println!("done: {n} pipelines ready");
            Ok(())
        }
        #[cfg(windows)]
        Command::NvProfile { mb, remove, exes } => {
            let own = std::env::current_exe()
                .ok()
                .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()));
            let names = nvprofile::exe_names(own.as_deref(), &exes);
            if remove {
                nvprofile::remove()
            } else if let Some(mb) = mb {
                nvprofile::install(mb, &names)
            } else {
                nvprofile::status(&names)
            }
        }
    }
}

fn show_config() -> Result<()> {
    let cfg = jaxe_core::Config::load()?;
    let game = match &cfg.game_dir {
        Some(p) if p.exists() => format!("{}", p.display()),
        Some(p) => format!("{}  (does not exist)", p.display()),
        None => "(not set)".to_owned(),
    };
    let tag = jaxe_core::i18n::language();
    let lang_name = jaxe_core::i18n::language_name(tag).unwrap_or(tag);
    println!("language    : {tag} ({lang_name})");
    println!("game_dir    : {game}");
    println!("cache_dir   : {}", cfg.cache_dir.display());
    println!("data_dir    : {}", cfg.data_dir.display());
    for p in cfg.game_dir.iter().chain([&cfg.cache_dir, &cfg.data_dir]) {
        if let Err(e) = jaxe_core::ensure_outside_repo(p) {
            println!("POLICY VIOLATION: {e}");
        }
    }
    Ok(())
}

 pub(crate) fn default_paths(paths: Vec<PathBuf>) -> Result<Vec<PathBuf>> {
    if !paths.is_empty() {
        return Ok(paths);
    }
    let game = jaxe_core::Config::load()?.game_dir;
    anyhow::ensure!(game.is_some(), "no paths given and JAXE_GAME_DIR is not set");
    Ok(game.into_iter().collect())
}

 fn view_limit_from_env(value: Option<&str>) -> Option<u32> {
    value.and_then(|value| value.trim().parse().ok())
}

#[cfg(test)]
mod view_limit_tests {
    use super::view_limit_from_env;

    #[test]
    fn view_limit_accepts_shell_whitespace() {
        assert_eq!(view_limit_from_env(Some(" 1024 ")), Some(1024));
        assert_eq!(view_limit_from_env(Some("1024 ")), Some(1024));
        assert_eq!(view_limit_from_env(Some("\t1024\n")), Some(1024));
    }

    #[test]
    fn view_limit_ignores_missing_or_invalid_values() {
        for value in [None, Some(""), Some("   "), Some("abc"), Some("4294967296")] {
            assert_eq!(view_limit_from_env(value), None, "{value:?}");
        }
    }
}
