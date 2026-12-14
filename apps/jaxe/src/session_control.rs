   use std::{path::{Path,PathBuf}, sync::atomic::{AtomicU8,AtomicU64,AtomicUsize,Ordering}, time::{Duration,Instant}};

static PHASE: AtomicU8 = AtomicU8::new(0);  
static BASELINE: AtomicU64 = AtomicU64::new(0);
static REQUEST: AtomicUsize = AtomicUsize::new(0);
static PENDING: AtomicUsize = AtomicUsize::new(0);

#[repr(C)]
struct Context { args:*mut u64, ret:*mut u64, argc:i32, retc:i32 }
unsafe fn native(address:usize)->bool {
    let mut args=[0u64;4];let mut ret=[0u64;4];
    let mut ctx=Context{args:args.as_mut_ptr(),ret:ret.as_mut_ptr(),argc:0,retc:4};
    unsafe { let call:unsafe extern "C" fn(*mut Context)=std::mem::transmute(address);call(&mut ctx); }
    ret[0]!=0
}
unsafe extern "C" fn script_tick(regs: *mut jaxe_loader::callhook::Regs) {
    if PHASE.load(Ordering::Acquire)==0 {return}
    let context=unsafe { (*regs).rcx as *const Context };
    if context.is_null() || unsafe { (*context).argc }<0 {return}
    unsafe { script_step(); }
}
unsafe fn script_step() {
    let phase=PHASE.load(Ordering::Acquire);
    if phase==1 && PHASE.compare_exchange(1,5,Ordering::AcqRel,Ordering::Relaxed).is_ok() {
        let accepted=unsafe { native(REQUEST.load(Ordering::Relaxed)) };
        PHASE.store(if accepted {2}else{4},Ordering::Release);
    }else if phase==2 && jaxe_hle::modules::xgamesave::progress_generation()>BASELINE.load(Ordering::Acquire)
        && PHASE.compare_exchange(2,5,Ordering::AcqRel,Ordering::Relaxed).is_ok() {
        let pending=unsafe { native(PENDING.load(Ordering::Relaxed)) };
        PHASE.store(if pending {2}else{3},Ordering::Release);
    }
}

fn request_id(text:&str)->Option<&str> {
    let mut lines=text.lines();if lines.next()? != "save-and-close" {return None}
    let id=lines.next()?;
    (id.len()==32&&id.bytes().all(|c|c.is_ascii_hexdigit())&&lines.next().is_none()).then_some(id)
}
fn response(dir:&Path,id:&str,status:&str)->std::io::Result<()> {
    let temp=dir.join("response.tmp");std::fs::write(&temp,format!("{status}\n{id}\n"))?;
    if dir.join("response.txt").exists(){std::fs::remove_file(dir.join("response.txt"))?;}
    std::fs::rename(temp,dir.join("response.txt"))
}
fn cancelled(dir:&Path,id:&str)->bool {
    std::fs::read_to_string(dir.join("cancel.txt")).is_ok_and(|s|s.trim()==id)
}
fn serve(dir:PathBuf) {
    let mut last=String::new();
    loop {
        std::thread::sleep(Duration::from_millis(100));
        let Ok(text)=std::fs::read_to_string(dir.join("request.txt")) else {continue};
        let Some(id)=request_id(&text) else {continue};
        if id==last || cancelled(&dir,id){continue}
        last=id.to_owned();
        BASELINE.store(jaxe_hle::modules::xgamesave::progress_generation(),Ordering::Release);
        PHASE.store(1,Ordering::Release);
        let start=Instant::now();let mut result="timeout";let mut previous=0;
        println!("ValProject     save request {id}, baseline {}",BASELINE.load(Ordering::Acquire));
        while start.elapsed()<Duration::from_secs(60) {
            if cancelled(&dir,id){result="cancelled";break}
            let phase=PHASE.load(Ordering::Acquire);
            if phase!=previous {println!("ValProject     save phase {phase}, progress generation {}",jaxe_hle::modules::xgamesave::progress_generation());previous=phase;}
            match phase {
                3=>{result="saved";break},4=>{result="refused";break},_=>{}
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        if result=="saved" {
            jaxe_hle::modules::xgamesave::written();
            if cancelled(&dir,id){result="cancelled"}
        }
        PHASE.store(0,Ordering::Release);
        if response(&dir,id,result).is_err(){continue}
        println!("ValProject     save-and-close: {result}");
        if result=="saved" && !cancelled(&dir,id) {
            jaxe_hle::modules::lifecycle::closed_by_user();return
        }
    }
}

 pub unsafe fn install(base:usize,size:usize,hash:&str) -> anyhow::Result<()> {
    let Some(dir)=std::env::var_os("VALPROJECT_SESSION_DIR").map(PathBuf::from) else {return Ok(())};
    anyhow::ensure!(dir.is_absolute()&&dir.is_dir(),"invalid launcher session directory");
    anyhow::ensure!(jaxe_game::identify(hash).is_some(),"save-and-close: unsupported title build");
    const REQ:usize=0x446_0fb0;const WAIT:usize=0x445_f840;const TICK:usize=0x450_4480;
    for (rva,expected) in [
        (REQ,&[0x56,0x57,0x48,0x83,0xec,0x28,0x83,0x79,0x10,0x00,0x48,0x89,0xce,0x78,0x2c][..]),
        (WAIT,&[0x56,0x57,0x48,0x83,0xec,0x28,0x83,0x79,0x10,0x00,0x48,0x89,0xce,0x78,0x2c][..]),
        (TICK,&[0x56,0x57,0x53,0x48,0x83,0xec,0x30][..]),
    ] {
        anyhow::ensure!(rva+expected.len()<=size,"save-and-close: native outside image");
        anyhow::ensure!(unsafe {std::slice::from_raw_parts((base+rva) as *const u8,expected.len())}==expected,"save-and-close: changed native signature");
    }
    REQUEST.store(base+REQ,Ordering::Relaxed);PENDING.store(base+WAIT,Ordering::Relaxed);
    unsafe { jaxe_loader::callhook::hook_entry(base+TICK,&[0x56,0x57,0x53,0x48,0x83,0xec,0x30],script_tick)?; }
    std::fs::write(dir.join("ready.txt"),format!("1\n{}\n",std::process::id()))?;
    std::thread::spawn(move||serve(dir));
    println!("ValProject     launcher save-and-close ready");Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    unsafe extern "C" fn refuse(ctx:*mut Context) { unsafe { *(*ctx).ret=0; } }
    unsafe extern "C" fn accept(ctx:*mut Context) { unsafe { *(*ctx).ret=1; } }
    #[test] fn accepting_a_request_is_not_a_saved_progress_acknowledgement() {
        BASELINE.store(jaxe_hle::modules::xgamesave::progress_generation(),Ordering::Release);
        REQUEST.store(refuse as *const () as usize,Ordering::Relaxed);
        PHASE.store(1,Ordering::Release);
        unsafe { script_step(); }
        assert_eq!(PHASE.load(Ordering::Acquire),4,"refusal must keep the game open");
        REQUEST.store(accept as *const () as usize,Ordering::Relaxed);
        PENDING.store(refuse as *const () as usize,Ordering::Relaxed);
        PHASE.store(1,Ordering::Release);
        unsafe { script_step(); }
        assert_eq!(PHASE.load(Ordering::Acquire),2);
        unsafe { script_step(); }
        assert_eq!(PHASE.load(Ordering::Acquire),2,"even an empty save queue cannot confirm a save without a fresh disk commit");
        PHASE.store(0,Ordering::Release);
    }
    #[test] fn only_a_scoped_save_request_is_accepted() {
        let id="0123456789abcdef0123456789abcdef";
        assert_eq!(request_id(&format!("save-and-close\n{id}\n")),Some(id));
        for text in ["kill\n0123456789abcdef0123456789abcdef\n","save-and-close\n../bad\n","save-and-close\n0123456789abcdef0123456789abcdef\nextra"] {assert_eq!(request_id(text),None)}
    }
}
