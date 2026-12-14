                      use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKVersion,DATA");
        println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKPath,DATA");
        println!("cargo:rustc-link-arg-bins=/NOIMPLIB");
        println!("cargo:rustc-link-arg-bins=/NOEXP");
        game_resources();
    }
    replacements();
}

 const STAGES: [(&str, &str); 4] = [("compute", "cs_6_6"), ("pixel", "ps_6_6"), ("vertex", "vs_6_6"), ("mesh", "ms_6_6")];

  fn profile(name: &str) -> Option<&'static str> {
    let (hash, stage) = name.split_once('.')?;
    if hash.len() != 16 || !hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return None;
    }
    STAGES.iter().find(|(s, _)| *s == stage).map(|(_, p)| *p)
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

 fn newest_include(dir: &Path, newest: &mut Option<SystemTime>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            newest_include(&path, newest);
        } else if matches!(path.extension().and_then(|e| e.to_str()), Some("hlsli" | "h")) {
            *newest = (*newest).max(modified(&path));
        }
    }
}

fn dxc() -> PathBuf {
    if let Some(named) = std::env::var_os("DXC").filter(|d| !d.is_empty()) {
        return named.into();
    }
    #[cfg(windows)]
    {
        let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
        let mut found: Vec<PathBuf> = std::fs::read_dir(kits)
            .into_iter()
            .flatten()
            .flatten()
            .map(|version| version.path().join("x64").join("dxc.exe"))
            .filter(|exe| exe.is_file())
            .collect();
        found.sort();
        if let Some(newest) = found.pop() {
            return newest;
        }
    }
    "dxc".into()
}

  fn compile(dxc: &Path, from: &Path, to: &Path, profile: &str) -> Result<(), String> {
    let part = to.with_extension("dxil.part");
    let run = Command::new(dxc)
        .args(["-nologo", "-T", profile, "-E", "main", "-HV", "2021", "-O3", "-Qstrip_reflect"])
        .arg(from)
        .arg("-Fo")
        .arg(&part)
        .output()
        .map_err(|e| format!("dxc ({}) did not start: {e}; name the compiler in DXC", dxc.display()))?;
    if !run.status.success() {
        return Err(format!("{}:\n{}", from.display(), String::from_utf8_lossy(&run.stderr)));
    }
    std::fs::rename(&part, to).map_err(|e| format!("{}: {e}", to.display()))
}

fn replacements() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    replacements_in(&repo.join("shaders").join("replace"), &repo.join("target").join("shader-replace"));
    replacements_in(
        &repo.join("shaders").join("replace").join("vignette"),
        &repo.join("target").join("shader-replace").join("vignette"),
    );
}

fn replacements_in(sources: &Path, out: &Path) {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let shaders = repo.join("shaders");
    let (sources, out) = (sources.to_path_buf(), out.to_path_buf());
    println!("cargo:rerun-if-changed={}", shaders.display());
    println!("cargo:rerun-if-changed={}", out.display());
    println!("cargo:rerun-if-env-changed=DXC");
    let Ok(entries) = std::fs::read_dir(&sources) else {
        return;
    };
    let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    files.sort();
    std::fs::create_dir_all(&out).unwrap_or_else(|e| panic!("{}: {e}", out.display()));
    let mut include = None;
    newest_include(&shaders, &mut include);
    let mut compiler: Option<PathBuf> = None;
    let mut failed: Vec<String> = Vec::new();
    for path in &files {
        let (Some(name), Some(kind)) =
            (path.file_stem().and_then(|s| s.to_str()), path.extension().and_then(|e| e.to_str()))
        else {
            continue;
        };
        if !matches!(kind, "hlsl" | "views" | "interface") {
            continue;
        }
        let Some(profile) = profile(name) else {
            failed.push(format!("{}: not named <16 hex digits>.<compute|pixel|vertex|mesh>.{kind}", path.display()));
            continue;
        };
        let from = modified(path);
        if kind != "hlsl" {
            let to = out.join(format!("{name}.{kind}"));
            if modified(&to) < from
                && let Err(e) = std::fs::copy(path, &to)
            {
                failed.push(format!("{}: {e}", to.display()));
            }
            continue;
        }
        let to = out.join(format!("{name}.dxil"));
        if modified(&to).is_some_and(|made| Some(made) >= from && Some(made) >= include) {
            continue;
        }
        if let Err(e) = compile(compiler.get_or_insert_with(dxc), path, &to, profile) {
            failed.push(e);
        }
    }
    assert!(failed.is_empty(), "replacement shaders:\n{}", failed.join("\n"));
}

 fn game_resources() {
    let icon = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/jaxe-gpu/assets/gta-vi.ico").canonicalize().expect("game icon");
    println!("cargo:rerun-if-changed={}", icon.display());
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    let rc = out.join("game-identity.rc");
    let resource = out.join("game-identity.res");
    let path = icon.to_string_lossy().trim_start_matches(r"\\?\").replace('\\', "/");
    let body = format!(r#"101 ICON "{path}"
1 VERSIONINFO
FILEVERSION 2,12,0,0
PRODUCTVERSION 2,12,0,0
FILEOS 0x40004
FILETYPE 1
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "040904B0"
  BEGIN
   VALUE "FileDescription", "GtaVI | ValProject\0"
   VALUE "ProductName", "ValProject Engine\0"
   VALUE "FileVersion", "2.12.0\0"
   VALUE "ProductVersion", "2.12.0\0"
   VALUE "Comments", "by Squirr\0"
  END
 END
 BLOCK "VarFileInfo"
 BEGIN
  VALUE "Translation", 0x409, 1200
 END
END
"#);
    std::fs::write(&rc, body).expect("game resource source");
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut compilers: Vec<_> = std::fs::read_dir(kits).into_iter().flatten().flatten()
        .map(|entry| entry.path().join("x64/rc.exe")).filter(|path| path.is_file()).collect();
    compilers.sort();
    let compiler = compilers.pop().unwrap_or_else(|| "rc.exe".into());
    let result = Command::new(&compiler).arg("/nologo").arg("/fo").arg(&resource).arg(&rc).output().expect("Windows SDK resource compiler");
    assert!(result.status.success(), "game resource: {} {}", String::from_utf8_lossy(&result.stdout), String::from_utf8_lossy(&result.stderr));
    println!("cargo:rustc-link-arg-bins={}", resource.display());
}
