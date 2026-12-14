#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde_json::{json, Value};

use std::os::windows::process::CommandExt;

use std::{

    fs,

    io::{Read, Seek, SeekFrom, Write},

    path::PathBuf,

    process::{Command, Stdio},

    sync::{Arc, Mutex},

};

const HIDDEN: u32 = 0x08000000;



struct Backend {

    root: PathBuf,

    hardware: Mutex<Option<Value>>,

    serial: Mutex<()>,

}



fn installation() -> PathBuf {

    let beside = std::env::current_exe()

        .unwrap()

        .parent()

        .unwrap()

        .to_path_buf();

    if beside.join("runtime/valproject.ps1").exists() { return beside.join("runtime"); }

    if beside.join("runtime/jaxe.ps1").exists() { return beside.join("runtime"); }

    if beside.join("jaxe.ps1").exists() {

        return beside;

    }

    #[cfg(debug_assertions)]

    if let Some(path) = std::env::var_os("JAXE_INSTALL_DIR") {

        return PathBuf::from(path);

    }

    #[cfg(debug_assertions)]

    return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../release");

    #[cfg(not(debug_assertions))]

    beside

}



fn bridge(backend: &Backend, operation: &str, mut payload: Value) -> Result<Value, String> {

    let _guard = backend.serial.lock().map_err(|_| "Bridge unavailable")?;

    let script = backend.root.join("launcher-bridge.ps1");

    if !script.is_file() {

        return Err(

            "Le dossier runtime du lanceur est incomplet (launcher-bridge.ps1)."

                .into(),

        );

    }

    if let Some(hw) = backend.hardware.lock().unwrap().as_ref() {

        payload["hardware"] = hw.clone();

    }

    let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into()));

    let ps = system.join("System32/WindowsPowerShell/v1.0/powershell.exe");

    let mut child = Command::new(ps)

        .args([

            "-NoProfile",

            "-NonInteractive",

            "-STA",

            "-ExecutionPolicy",

            "Bypass",

            "-File",

        ])

        .arg(&script)

        .args(["-Operation", operation])

        .env(

            "PSModulePath",

            system.join("System32/WindowsPowerShell/v1.0/Modules"),

        )

        .current_dir(&backend.root)

        .creation_flags(HIDDEN)

        .stdin(Stdio::piped())

        .stdout(Stdio::piped())

        .stderr(Stdio::piped())

        .spawn()

        .map_err(|e| e.to_string())?;

    child

        .stdin

        .take()

        .ok_or("Bridge stdin unavailable")?

        .write_all(payload.to_string().as_bytes())

        .map_err(|e| e.to_string())?;

    let output = child.wait_with_output().map_err(|e| e.to_string())?;

    let stdout = String::from_utf8_lossy(&output.stdout);

    let value = stdout

        .lines()

        .rev()

        .find_map(|line| serde_json::from_str::<Value>(line.trim_start_matches('\u{feff}')).ok())

        .ok_or_else(|| {

            format!(

                "Réponse du moteur illisible. {}",

                String::from_utf8_lossy(&output.stderr)

                    .chars()

                    .take(500)

                    .collect::<String>()

            )

        })?;

    if value["success"] != true {

        return Err(value["error"]

            .as_str()

            .unwrap_or("Opération interrompue")

            .to_string());

    }

    if let Some(hw) = value.get("hardware") {

        *backend.hardware.lock().unwrap() = Some(hw.clone());

    }

    Ok(value)

}



#[tauri::command]

async fn request(

    state: tauri::State<'_, Arc<Backend>>,

    operation: String,

    payload: Value,

) -> Result<Value, String> {

    if !matches!(

        operation.as_str(),

        "snapshot" | "save" | "profile" | "slot" | "action" | "session" | "discover" | "diagnostic" | "savegame" | "benchmark" | "downloads" | "modscenario"

    ) {

        return Err("Unknown operation".into());

    }

    let backend = state.inner().clone();

    tauri::async_runtime::spawn_blocking(move || bridge(&backend, &operation, payload))

        .await

        .map_err(|e| e.to_string())?

}



fn state_root(root: &std::path::Path) -> PathBuf {

    fs::read_to_string(root.join("state-root.txt")).ok()

        .map(|s| PathBuf::from(s.trim_start_matches('\u{feff}').trim()))

        .filter(|p| p.is_absolute()).unwrap_or_else(||root.to_path_buf())

}



#[tauri::command]

fn benchmark_state(state: tauri::State<'_, Arc<Backend>>) -> Result<Value,String> {

    let base=state_root(&state.root).join("benchmarks");

    let current=base.join("current.json");

    if !current.exists(){return Ok(json!({"status":"idle","progress":0,"report":null}))}

    let parse=|path:PathBuf|->Result<Value,String>{let text=fs::read_to_string(path).map_err(|e|e.to_string())?;serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e|e.to_string())};

    let owner=parse(current)?;

    let id=owner["id"].as_str().filter(|s|s.len()==32&&s.bytes().all(|c|c.is_ascii_hexdigit())).ok_or("Identifiant du benchmark invalide")?;

    let job=base.join(id);let mut result=parse(job.join("state.json"))?;

    if job.join("report.json").exists(){result["report"]=parse(job.join("report.json"))?;}

    if !matches!(result["status"].as_str(),Some("completed"|"failed"|"cancelled")) {

        if let Some(pid)=owner["pid"].as_u64(){

            #[link(name="kernel32")]

            extern "system"{fn OpenProcess(access:u32,inherit:i32,pid:u32)->isize;fn GetExitCodeProcess(handle:isize,code:*mut u32)->i32;fn CloseHandle(handle:isize)->i32;}

            let alive=unsafe{let h=OpenProcess(0x1000,0,pid as u32);if h==0{false}else{let mut code=0;let ok=GetExitCodeProcess(h,&mut code)!=0;CloseHandle(h);ok&&code==259}};

            if !alive {result["status"]=json!("failed");result["message"]=json!("Le processus de benchmark est arrêté. Les mesures précédentes sont conservées.");}

        }

    }

    Ok(result)

}



#[tauri::command]
fn download_state(state:tauri::State<'_,Arc<Backend>>)->Result<Value,String> {
    let base=state_root(&state.root).join("setup/qbittorrent");
    let parse=|p:PathBuf|->Result<Value,String>{let text=fs::read_to_string(p).map_err(|e|e.to_string())?;serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e|e.to_string())};
    if !base.join("current.json").exists(){return Ok(json!({"status":"idle"}))}
    let owner=parse(base.join("current.json"))?;
    let id=owner["id"].as_str().filter(|s|s.len()==32&&s.bytes().all(|c|c.is_ascii_hexdigit())).ok_or("Identifiant d'installation invalide")?;
    let mut result=parse(base.join(id).join("state.json"))?;
    if matches!(result["status"].as_str(),Some("preparing"|"installing"|"checking")) {
        #[repr(C)]struct FileTime{low:u32,high:u32}
        #[link(name="kernel32")]
        extern "system"{fn OpenProcess(access:u32,inherit:i32,pid:u32)->isize;fn GetExitCodeProcess(handle:isize,code:*mut u32)->i32;fn GetProcessTimes(handle:isize,created:*mut FileTime,exited:*mut FileTime,kernel:*mut FileTime,user:*mut FileTime)->i32;fn CloseHandle(handle:isize)->i32;}
        let alive=owner["pid"].as_u64().and_then(|n|u32::try_from(n).ok()).zip(owner["startTicks"].as_str().and_then(|s|s.parse::<u64>().ok())).is_some_and(|(pid,start)|unsafe{
            let handle=OpenProcess(0x1000,0,pid);if handle==0{return false}
            let mut times=[FileTime{low:0,high:0},FileTime{low:0,high:0},FileTime{low:0,high:0},FileTime{low:0,high:0}];let t=times.as_mut_ptr();let mut code=0;
            let ok=GetExitCodeProcess(handle,&mut code)!=0&&code==259&&GetProcessTimes(handle,t,t.add(1),t.add(2),t.add(3))!=0&&(u64::from(times[0].high)<<32|u64::from(times[0].low))==start;
            CloseHandle(handle);ok
        });
        if !alive {result["status"]=json!("failed");result["message"]=json!("Le programme d'installation est arrêté. Vous pouvez réessayer ou utiliser le site officiel.");}
    }
    Ok(result)
}

#[tauri::command]
fn setup_source(kind:String)->Result<(),String>{
    let url=match kind.as_str(){"download"=>"https://www.qbittorrent.org/download","help"=>"https://github.com/qbittorrent/qBittorrent/wiki/Frequently-Asked-Questions#hotkeys",_=>return Err("Source inconnue".into())};
    Command::new("explorer.exe").arg(url).creation_flags(HIDDEN).spawn().map_err(|e|e.to_string())?;Ok(())
}

fn setting(root: &std::path::Path, key: &str) -> Option<String> {

    fs::read_to_string(state_root(root).join("ValProject.ini")).or_else(|_|fs::read_to_string(state_root(root).join("jaxe.ini")))

        .ok()?

        .trim_start_matches('\u{feff}')

        .lines()

        .find_map(|line| {

            line.split_once('=')

                .filter(|(k, _)| *k == key)

                .map(|(_, v)| v.to_string())

        })

}



#[tauri::command]

fn open_folder(state: tauri::State<'_, Arc<Backend>>, kind: String) -> Result<(), String> {

    let root = &state.root;

    let (path, create) = match kind.as_str() {

        "game" => (

            PathBuf::from(setting(root, "GameDir").ok_or("Choisissez le dossier du jeu.")?),

            false,

        ),

        "data" => {

            let mode=if setting(root,"SessionMode").as_deref()==Some("Modded"){"Modded"}else{"Story"};

            let number=setting(root,&format!("{mode}Slot")).filter(|n|n=="1"||n=="2").unwrap_or("1".into());

            (state_root(root).join("save-slots").join(mode).join(number),true)

        },

        "mods" => (root.join("mods"), true),

        "scripts" => (root.join("bin/scripts"), true),

        "logs" => (state_root(root).join("logs"), true),

        "cache" => (

            setting(root, "CacheDir")

                .filter(|s| !s.is_empty())

                .map(PathBuf::from)

                .unwrap_or_else(|| {

                    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())

                        .join("ValProject/cache")

                }),

            false,

        ),

        _ => return Err("Unknown folder".into()),

    };

    if create {

        fs::create_dir_all(&path).map_err(|e| e.to_string())?;

    }

    if !path.is_dir() {

        return Err("Ce dossier n’existe pas encore.".into());

    }

    Command::new("explorer.exe")

        .arg(path)

        .creation_flags(HIDDEN)

        .spawn()

        .map_err(|e| e.to_string())?;

    Ok(())

}



fn tail(path: &std::path::Path) -> String {

    let Ok(mut file) = fs::File::open(path) else {

        return String::new();

    };

    let size = file.metadata().map(|m| m.len()).unwrap_or_default();

    let _ = file.seek(SeekFrom::Start(size.saturating_sub(32 * 1024)));

    let mut bytes = Vec::new();

    let _ = file.read_to_end(&mut bytes);

    let text = String::from_utf8_lossy(&bytes);

    let lines: Vec<_> = text.lines().collect();

    lines[lines.len().saturating_sub(120)..].join("\n")

}



fn session_status(root:&std::path::Path)->Value {

    let unavailable=|reason:&str|json!({"ownedRunning":false,"canStop":false,"sessionId":"","sessionPid":0,"stopReason":reason});

    let Ok(text)=fs::read_to_string(state_root(root).join("active-session.json")) else {return unavailable("Cette partie doit être lancée depuis cette version de ValProject.")};

    let Ok(owner)=serde_json::from_str::<Value>(text.trim_start_matches('\u{feff}')) else {return unavailable("Session invalide.")};

    let Some(id)=owner["id"].as_str().filter(|s|s.len()==32&&s.bytes().all(|c|c.is_ascii_hexdigit())) else {return unavailable("Session invalide.")};

    let Some(pid)=owner["pid"].as_u64().and_then(|n|u32::try_from(n).ok()) else {return unavailable("Processus invalide.")};

    let expected=root.join("bin/ValProject.Engine.exe");

    let same_path=|a:&str,b:&std::path::Path|a.replace('/',"\\").eq_ignore_ascii_case(&b.to_string_lossy().replace('/',"\\"));

    let Some(engine)=owner["engine"].as_str().filter(|p|same_path(p,&expected)) else {return unavailable("Le jeu appartient à une autre installation.")};

    let directory=state_root(root).join("sessions").join(id);

    if !owner["directory"].as_str().is_some_and(|p|same_path(p,&directory)) {return unavailable("Dossier de session invalide.")}

    let Some(start)=owner["startTicks"].as_str().and_then(|s|s.parse::<u64>().ok()) else {return unavailable("Date du processus invalide.")};

    #[repr(C)]struct FileTime{low:u32,high:u32}

    #[link(name="kernel32")]

    extern "system" {

        fn OpenProcess(access:u32,inherit:i32,pid:u32)->isize;

        fn GetProcessTimes(handle:isize,created:*mut FileTime,exited:*mut FileTime,kernel:*mut FileTime,user:*mut FileTime)->i32;

        fn QueryFullProcessImageNameW(handle:isize,flags:u32,path:*mut u16,size:*mut u32)->i32;

        fn GetExitCodeProcess(handle:isize,code:*mut u32)->i32;

        fn CloseHandle(handle:isize)->i32;

    }

    let valid=unsafe {

        let handle=OpenProcess(0x1000,0,pid);if handle==0 {false}else{

            let mut times=[FileTime{low:0,high:0},FileTime{low:0,high:0},FileTime{low:0,high:0},FileTime{low:0,high:0}];

            let mut path=vec![0u16;32768];let mut len=path.len() as u32;let mut code=0;

            let t=times.as_mut_ptr();

            let ok=GetProcessTimes(handle,t,t.add(1),t.add(2),t.add(3))!=0

                && (u64::from(times[0].high)<<32|u64::from(times[0].low))==start

                && QueryFullProcessImageNameW(handle,0,path.as_mut_ptr(),&mut len)!=0

                && String::from_utf16_lossy(&path[..len as usize]).eq_ignore_ascii_case(engine)

                && GetExitCodeProcess(handle,&mut code)!=0 && code==259;

            CloseHandle(handle);ok

        }

    };

    if !valid {return unavailable("La partie est déjà terminée.")}

    let ready=fs::read_to_string(directory.join("ready.txt")).is_ok_and(|s|s==format!("1\n{pid}\n"));

    json!({"ownedRunning":true,"canStop":ready,"sessionId":id,"sessionPid":pid,"stopReason":if ready {""}else{"Le contrôle de sauvegarde démarre encore."}})

}



#[tauri::command]

async fn status(state: tauri::State<'_, Arc<Backend>>) -> Result<Value, String> {

    let root = state.root.clone();

    tauri::async_runtime::spawn_blocking(move|| {

        let running=["ValProject.Engine.exe","jaxe.exe"].iter().any(|name| {

            Command::new("tasklist.exe").args(["/FI",&format!("IMAGENAME eq {name}"),"/FO","CSV","/NH"]).creation_flags(HIDDEN).output()

                .map(|o|String::from_utf8_lossy(&o.stdout).to_ascii_lowercase().contains(&format!("\"{}\"",name.to_ascii_lowercase()))).unwrap_or(false)

        });

        let mut files=fs::read_dir(state_root(&root).join("logs")).ok().into_iter().flatten().filter_map(Result::ok)

            .filter(|e|e.path().extension().is_some_and(|x|x=="log" || x=="err"))

            .filter_map(|e|Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect::<Vec<_>>();

        files.sort_by_key(|x|x.0);

        let latest=files.last().map(|(_,p)|p);

        let owner=session_status(&root);

        let mut result=json!({"running":running||owner["ownedRunning"]==true,"log":latest.map(|p|tail(p)).unwrap_or_default(),"logFile":latest.and_then(|p|p.file_name()).map(|p|p.to_string_lossy())});

        for key in ["canStop","sessionId","sessionPid","stopReason"] {result[key]=owner[key].clone();}

        result

    }).await.map_err(|e|e.to_string())

}



#[tauri::command]

fn bindings(state: tauri::State<'_, Arc<Backend>>, text: Option<String>) -> Result<Value, String> {

    let root = &state.root;

    let extra = setting(root, "Extra").unwrap_or_default();

    let custom = extra

        .split(';')

        .filter_map(|s| s.trim().strip_prefix("VALPROJECT_MNK_BINDINGS=").or_else(||s.trim().strip_prefix("JAXE_MNK_BINDINGS=")))

        .last()

        .filter(|s| !s.is_empty());

    let beside = root.join("bin/bindings.ini");

    let path = custom

        .map(PathBuf::from)

        .or_else(|| {

            std::env::var_os("JAXE_MNK_BINDINGS")

                .filter(|p| !p.is_empty())

                .map(PathBuf::from)

        })

        .unwrap_or_else(|| {

            if beside.exists() {

                beside

            } else {

                PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())

                    .join("ValProject/bindings.ini")

            }

        });

    if let Some(text) = text {

        if text.len() > 65536 || text.contains('\0') {

            return Err("Fichier de touches invalide ou trop grand.".into());

        }

        if let Some(parent) = path.parent() {

            fs::create_dir_all(parent).map_err(|e| e.to_string())?;

        }

        if path.exists() {

            let storage = state_root(root);

            let backup = if storage == *root { path.with_extension("ini.backup") }

                else { storage.join("archives/controls/bindings.ini.backup") };

            if let Some(parent) = backup.parent() { fs::create_dir_all(parent).map_err(|e|e.to_string())?; }

            fs::copy(&path, backup).map_err(|e| e.to_string())?;

        }

        fs::write(&path, text).map_err(|e| e.to_string())?;

    }

    let text = if path.exists() {

        fs::read_to_string(&path).map_err(|e| e.to_string())?

    } else {

        include_str!("../../../bindings.ini").to_string()

    };

    Ok(json!({"text":text,"path":path.to_string_lossy(),"labels":binding_labels()}))

}



fn binding_labels() -> Value {

    #[cfg(windows)]

    {

        #[link(name="user32")]

        extern "system" {

            fn GetKeyboardLayout(thread: u32) -> isize;

            fn MapVirtualKeyExW(code: u32, kind: u32, layout: isize) -> u32;

        }


        let scans=[0x1E,0x30,0x2E,0x20,0x12,0x21,0x22,0x23,0x17,0x24,0x25,0x26,0x32,0x31,0x18,0x19,0x10,0x13,0x1F,0x14,0x16,0x2F,0x11,0x2D,0x15,0x2C];

        let layout=unsafe {GetKeyboardLayout(0)};

        let mut labels=serde_json::Map::new();

        for (index,scan) in scans.into_iter().enumerate() {

            let vk=unsafe {MapVirtualKeyExW(scan,1,layout)};

            let printed=unsafe {MapVirtualKeyExW(vk,2,layout)} & 0xFFFF;

            if let Some(letter)=char::from_u32(printed).filter(|c|!c.is_control()) {

                labels.insert(char::from(b'A'+index as u8).to_string(),json!(letter.to_string()));

            }

        }

        Value::Object(labels)

    }

    #[cfg(not(windows))]

    {json!({})}

}



fn language_for_langid(langid: u16) -> &'static str {
    match langid & 0x03ff {
        0x0c => "fr",
        0x19 => "ru",
        0x16 => "pt",
        0x07 => "de",
        0x0a => "es",
        _ => "en",
    }
}

#[tauri::command]
fn system_language() -> String {
    #[link(name = "kernel32")]
    extern "system" { fn GetUserDefaultUILanguage() -> u16; }
    language_for_langid(unsafe { GetUserDefaultUILanguage() }).to_string()
}

#[cfg(test)]
mod language_tests {
    use super::language_for_langid;
    #[test]
    fn windows_display_language_and_regional_variants() {
        for id in [0x040c, 0x080c, 0x0c0c] { assert_eq!(language_for_langid(id), "fr"); }
        for id in [0x0409, 0x0809, 0x0c09] { assert_eq!(language_for_langid(id), "en"); }
        assert_eq!(language_for_langid(0x0419), "ru");
        for id in [0x0416, 0x0816] { assert_eq!(language_for_langid(id), "pt"); }
        for id in [0x0407, 0x0807, 0x0c07] { assert_eq!(language_for_langid(id), "de"); }
        for id in [0x040a, 0x080a, 0x0c0a] { assert_eq!(language_for_langid(id), "es"); }
        for id in [0x0410, 0x0411, 0x0804, 0] { assert_eq!(language_for_langid(id), "en"); }
    }
}

fn main() {

    tauri::Builder::default()

        .plugin(tauri_plugin_dialog::init())

        .manage(Arc::new(Backend {

            root: installation(),

            hardware: Mutex::new(None),

            serial: Mutex::new(()),

        }))

        .invoke_handler(tauri::generate_handler![

            request,
            system_language,

            open_folder,

            status,

            benchmark_state,
            download_state,
            setup_source,

            bindings

        ])

        .run(tauri::generate_context!())

        .expect("Impossible de démarrer ValProject");

}

