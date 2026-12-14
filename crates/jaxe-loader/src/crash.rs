          use std::ptr::null_mut;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};
use windows_sys::Win32::Foundation::{
    EXCEPTION_ACCESS_VIOLATION, EXCEPTION_BREAKPOINT, EXCEPTION_ILLEGAL_INSTRUCTION,
    EXCEPTION_INT_DIVIDE_BY_ZERO, EXCEPTION_PRIV_INSTRUCTION, EXCEPTION_STACK_OVERFLOW, HMODULE,
};

use windows_sys::Win32::System::Diagnostics::Debug::{
    AddVectoredExceptionHandler, CONTEXT, EXCEPTION_POINTERS, M128A, RtlLookupFunctionEntry,
    RtlVirtualUnwind, SetUnhandledExceptionFilter, UNW_FLAG_NHANDLER,
};
use windows_sys::Win32::System::LibraryLoader::{
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
    GetModuleFileNameW, GetModuleHandleExW,
};
use windows_sys::Win32::System::Threading::GetCurrentThreadStackLimits;

const EXCEPTION_CONTINUE_SEARCH: i32 = 0;
 pub(crate) const MAX_FRAMES: usize = 40;

 static LOG: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

  pub fn log_crashes_to(file: std::path::PathBuf) {
    if LOG.set(file).is_ok() {
        let print = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            print(info);
            append_to_log(&format!(
                "jaxe: panic on thread {:?}: {info}\n{}",
                std::thread::current().name().unwrap_or("?"),
                title_output()
            ));
        }));
    }
}

  pub fn log_crash(text: &str) {
    let text = format!("{text}
{}", title_output());
    eprint!("{text}");
    append_to_log(&text);
}

fn append_to_log(text: &str) {
    use std::io::Write;
    let Some(file) = LOG.get() else { return };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let opened = std::fs::OpenOptions::new().create(true).append(true).open(file);
    if let Ok(mut f) = opened {
        let _ = write!(f, "unix time {now}, process {}\n{text}\n", std::process::id());
    }
}

 static SAID: std::sync::Mutex<std::collections::VecDeque<String>> =
    std::sync::Mutex::new(std::collections::VecDeque::new());
const SAID_LINES: usize = 8;

 pub fn note_title_output(line: &str) {
    if line.is_empty() {
        return;
    }
    let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
    if said.len() == SAID_LINES {
        said.pop_front();
    }
    said.push_back(line.to_owned());
}

  fn title_output() -> String {
    let Ok(said) = SAID.try_lock() else {
        return String::new();
    };
    said.iter().map(|l| format!("  title said: {l}\n")).collect()
}

 pub fn report_crashes() {
    unsafe extern "system" fn filter(info: *const EXCEPTION_POINTERS) -> i32 {
        unsafe { report_unhandled(info) };
        EXCEPTION_CONTINUE_SEARCH
    }
    crate::console_insn::read_settings();
    unsafe {
        AddVectoredExceptionHandler(0, Some(handler));
        SetUnhandledExceptionFilter(Some(filter));
    }
    #[cfg(feature = "diagnostics")]
    crate::tls_watch::install();
}

 const FATAL: [i32; 6] = [
    EXCEPTION_ACCESS_VIOLATION,
    EXCEPTION_ILLEGAL_INSTRUCTION,
    EXCEPTION_PRIV_INSTRUCTION,
    EXCEPTION_INT_DIVIDE_BY_ZERO,
    EXCEPTION_STACK_OVERFLOW,
    EXCEPTION_BREAKPOINT,
];

 const REPORT_SITES: usize = 32;
 const FULL_REPORTS: u32 = 3;

    struct Repeats {
    at: [AtomicUsize; REPORT_SITES],
    seen: [AtomicU32; REPORT_SITES],
}

 #[derive(Debug, PartialEq, Eq)]
enum Verdict {
    Full,
         Count(u32),
    Nothing,
}

impl Repeats {
    const fn new() -> Self {
        Repeats {
            at: [const { AtomicUsize::new(0) }; REPORT_SITES],
            seen: [const { AtomicU32::new(0) }; REPORT_SITES],
        }
    }

              fn note(&self, at: usize) -> Verdict {
        if at == 0 {
            return Verdict::Full;
        }
        for i in 0..REPORT_SITES {
            let mut have = self.at[i].load(Relaxed);
            if have == 0 {
                have = self.at[i].compare_exchange(0, at, Relaxed, Relaxed).map_or_else(|other| other, |_| at);
            }
            if have == at {
                let n = self.seen[i].fetch_add(1, Relaxed).saturating_add(1);
                return if n <= FULL_REPORTS {
                    Verdict::Full
                } else if n >= 10 && is_power_of_ten(n) {
                    Verdict::Count(n)
                } else {
                    Verdict::Nothing
                };
            }
        }
        Verdict::Full
    }
}

     fn fault_key(code: i32, at: usize, data: usize) -> usize {
    let mut key = at as u64;
    key = key.rotate_left(21) ^ u64::from(code as u32).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    key = key.rotate_left(21) ^ (data as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    (key | 1) as usize
}

fn is_power_of_ten(mut n: u32) -> bool {
    while n >= 10 && n.is_multiple_of(10) {
        n /= 10;
    }
    n == 1
}

static REPEATS: Repeats = Repeats::new();

    unsafe fn emulate_amd_only(info: *mut EXCEPTION_POINTERS) -> bool {
    unsafe {
        let record = &*(*info).ExceptionRecord;
        let context = &mut *(*info).ContextRecord;
        if record.ExceptionCode != EXCEPTION_ILLEGAL_INSTRUCTION {
            return false;
        }
        let code = context.Rip as *const u8;
        match code.cast::<[u8; 3]>().read_unaligned() {
            [0x0f, 0x01, 0xfc] => ((context.Rax & !63) as *mut u8).write_bytes(0, 64),
            [0x0f, 0x01, 0xfa] => {}
            [0x0f, 0x01, 0xfb] => std::thread::yield_now(),
            _ => {
                let room = 0x1000 - (context.Rip as usize & 0xfff);
                let mut bytes = [0u8; 32];
                let n = room.min(bytes.len());
                std::ptr::copy_nonoverlapping(code, bytes.as_mut_ptr(), n);
                if let Some(pass) = clwb_loop(&bytes[..n]) {
                    let limit = *gpr(context, pass.limit);
                    let base = gpr(context, pass.base);
                    *base = if *base <= limit {
                        base.wrapping_add(((limit - *base) / 64 + 1) * 64)
                    } else {
                        base.wrapping_add(64)
                    };
                    let flags = cmp_flags(*base, limit);
                    context.EFlags = context.EFlags & !CMP_FLAGS | flags;
                    context.Rip += pass.len as u64;
                    return true;
                }
                if n >= 15
                    && let Some(len) = clwb_len(bytes[..15].try_into().unwrap_or([0; 15]))
                {
                    context.Rip += len as u64;
                    return true;
                }
                let Some(len) = sse4a(code, &mut context.Anonymous.FltSave.XmmRegisters) else {
                    return false;
                };
                context.Rip += len as u64;
                return true;
            }
        }
        context.Rip += 3;
    }
    true
}

  fn clwb_len(code: [u8; 15]) -> Option<usize> {
    let at = if code[1] & 0xf0 == 0x40 { 2 } else { 1 };
    if code[0] != 0x66 || code[at] != 0x0f || code[at + 1] != 0xae {
        return None;
    }
    let modrm = code[at + 2];
    let (mode, rm) = (modrm >> 6, modrm & 7);
    if mode == 3 || (modrm >> 3) & 7 != 6 {
        return None;
    }
    let mut len = at + 3;
    let mut base = rm;
    if rm == 4 {
        base = code[len] & 7;
        len += 1;
    }
    len += match mode {
        0 if rm == 5 || (rm == 4 && base == 5) => 4,
        1 => 1,
        2 => 4,
        _ => 0,
    };
    Some(len)
}

             struct ClwbLoop {
    base: u8,
    limit: u8,
         len: usize,
}

fn clwb_loop(code: &[u8]) -> Option<ClwbLoop> {
    let (rex, at) = match code.get(1)? {
        0x40 | 0x41 => (code[1], 2),
        _ => (0, 1),
    };
    if *code.first()? != 0x66 || code.get(at..at + 2)? != [0x0f, 0xae] {
        return None;
    }
    let modrm = *code.get(at + 2)?;
    let rm = modrm & 7;
    if modrm >> 6 != 0 || (modrm >> 3) & 7 != 6 || rm == 4 || rm == 5 {
        return None;
    }
    let base = rm | (rex & 1) << 3;
    let add = at + 3;
    if *code.get(add..add + 4)? != [0x48 | base >> 3, 0x83, 0xc0 | (base & 7), 0x40] {
        return None;
    }
    let cmp = add + 4;
    let &[cmp_rex @ 0x48..=0x4f, 0x39, cmp_modrm] = code.get(cmp..cmp + 3)? else {
        return None;
    };
    if cmp_modrm >> 6 != 3 || (cmp_modrm & 7 | (cmp_rex & 1) << 3) != base {
        return None;
    }
    let limit = (cmp_modrm >> 3) & 7 | (cmp_rex & 4) << 1;
    let jump = cmp + 3;
    let len = jump + 2;
    if *code.get(jump)? != 0x76 || i64::from(*code.get(jump + 1)? as i8) != -(len as i64) {
        return None;
    }
    (limit != base).then_some(ClwbLoop { base, limit, len })
}

 fn gpr(context: &mut CONTEXT, n: u8) -> &mut u64 {
    match n & 15 {
        0 => &mut context.Rax,
        1 => &mut context.Rcx,
        2 => &mut context.Rdx,
        3 => &mut context.Rbx,
        4 => &mut context.Rsp,
        5 => &mut context.Rbp,
        6 => &mut context.Rsi,
        7 => &mut context.Rdi,
        8 => &mut context.R8,
        9 => &mut context.R9,
        10 => &mut context.R10,
        11 => &mut context.R11,
        12 => &mut context.R12,
        13 => &mut context.R13,
        14 => &mut context.R14,
        _ => &mut context.R15,
    }
}

 fn cmp_flags(a: u64, b: u64) -> u32 {
    let r = a.wrapping_sub(b);
    u32::from(a < b)
        | u32::from((r as u8).count_ones().is_multiple_of(2)) << 2
        | (((a ^ b ^ r) >> 4) as u32 & 1) << 4
        | u32::from(r == 0) << 6
        | ((r >> 63) as u32) << 7
        | ((((a ^ b) & (a ^ r)) >> 63) as u32) << 11
}
const CMP_FLAGS: u32 = 0x8d5;

  unsafe fn sse4a(code: *const u8, xmm: &mut [M128A; 16]) -> Option<usize> {
    let b = |i: usize| unsafe { code.add(i).read() };
    let prefix = b(0);
    let (rex, at) = if b(1) & 0xf0 == 0x40 {
        (b(1), 2)
    } else {
        (0, 1)
    };
    if !matches!(prefix, 0x66 | 0xf2) || b(at) != 0x0f || !matches!(b(at + 1), 0x78 | 0x79) {
        return None;
    }
    let modrm = b(at + 2);
    if modrm >> 6 != 3 {
        return None;
    }
    let dst = usize::from((modrm >> 3) & 7 | (rex & 4) << 1);
    let src = usize::from(modrm & 7 | (rex & 1) << 3);
    let immediate = b(at + 1) == 0x78;
    let (fields, len) = if immediate {
        ((b(at + 3), b(at + 4)), at + 5)
    } else {
        let f = if prefix == 0x66 { xmm[src].Low } else { xmm[src].High as u64 };
        ((f as u8, (f >> 8) as u8), at + 3)
    };
    let (n, at_bit) = (u32::from(fields.0 & 63), u32::from(fields.1 & 63));
    let bits = if n == 0 { 64 } else { n };
    let mask = if bits == 64 { u64::MAX } else { (1u64 << bits) - 1 };
    if prefix == 0x66 {
        if immediate && (modrm >> 3) & 7 != 0 {
            return None;
        }
        let target = if immediate { src } else { dst };
        xmm[target].Low = (xmm[target].Low >> at_bit) & mask;
    } else {
        let value = (xmm[src].Low & mask) << at_bit;
        xmm[dst].Low = xmm[dst].Low & !(mask << at_bit) | value;
    }
    Some(len)
}

unsafe extern "system" fn handler(info: *mut EXCEPTION_POINTERS) -> i32 {
    if info.is_null() {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    let pointers = unsafe { &*info };
    if pointers.ExceptionRecord.is_null() || pointers.ContextRecord.is_null() {
        return EXCEPTION_CONTINUE_SEARCH;
    }

    if unsafe { (*pointers.ExceptionRecord).ExceptionCode } == EXCEPTION_ILLEGAL_INSTRUCTION {
        let r = unsafe { crate::console_insn::emulate(&mut *(*info).ContextRecord) };
        if r != 0 {
            return r;
        }
    }
    if unsafe { emulate_amd_only(info) } {
        return -1;  
    }
    let (code, at, data) = unsafe {
        let record = &*(*info).ExceptionRecord;
        let data = if record.ExceptionCode == EXCEPTION_ACCESS_VIOLATION && record.NumberParameters >= 2 {
            record.ExceptionInformation[1]
        } else {
            0
        };
        (record.ExceptionCode, record.ExceptionAddress as usize, data)
    };
    if FATAL.contains(&code) {
        match REPEATS.note(fault_key(code, at, data)) {
            Verdict::Full => unsafe { report("first-chance exception", info, false) },
            Verdict::Count(n) => eprintln!(
                "jaxe: first-chance exception {:#010x} at {} again: {n} times so far (the full report is said {FULL_REPORTS} times for one fault at one place)",
                code as u32,
                locate(at)
            ),
            Verdict::Nothing => {}
        }
    }
    EXCEPTION_CONTINUE_SEARCH
}

     pub unsafe fn report_unhandled(info: *const EXCEPTION_POINTERS) {
    unsafe { report("unhandled exception", info, true) };
}

       unsafe fn instruction_bytes(at: usize) -> String {
    let n = (0x1000 - (at & 0xfff)).min(15);
    let bytes = unsafe { std::slice::from_raw_parts(at as *const u8, n) };
    let hex: Vec<_> = bytes.iter().map(|b| format!("{b:02x}")).collect();
    hex.join(" ")
}

 const CPP_EXCEPTION: i32 = 0xE06D_7363_u32 as i32;
const CPP_MAGIC: usize = 0x1993_0520;

      unsafe fn thrown(p: &[usize]) -> Option<String> {
    if p.len() < 4 || p[0] != CPP_MAGIC || p[2] == 0 || p[3] == 0 {
        return None;
    }

    const MAX_CATCHABLE_TYPES: usize = 64;
    let rva = |at: usize| -> Option<usize> {
        if at == 0 {
            return None;
        }
        let value = unsafe { (at as *const u32).read_unaligned() } as usize;
        (value != 0).then_some(value)
    };

    let types = p[3].checked_add(rva(p[2].checked_add(12)?)?)?;
    let count = unsafe { (types as *const u32).read_unaligned() } as usize;
    if count == 0 || count > MAX_CATCHABLE_TYPES {
        return None;
    }

    let name = |i: usize| -> Option<String> {
        let entry = types.checked_add(4usize.checked_add(i.checked_mul(4)?)?)?;
        let catchable = p[3].checked_add(rva(entry)?)?;
        let descriptor = p[3].checked_add(rva(catchable.checked_add(4)?)?)?;
        let at = descriptor.checked_add(16)?;
        Some(unsafe {
            std::ffi::CStr::from_ptr(at as *const std::ffi::c_char)
                .to_string_lossy()
                .into_owned()
        })
    };

    let first = name(0)?;
    let value = match first.as_str() {
        ".H" | ".I" | ".J" | ".K" if p[1] != 0 => {
            let value = unsafe { (p[1] as *const u32).read_unaligned() };
            format!(" = {value:#010x}")
        }
        _ if (0..count).any(|i| name(i).as_deref() == Some(".?AVexception@std@@")) => {
            if p[1] == 0 {
                String::new()
            } else {
                let at = p[1].checked_add(std::mem::size_of::<usize>())?;
                let message = unsafe { (at as *const *const std::ffi::c_char).read_unaligned() };
                if message.is_null() {
                    String::new()
                } else {
                    format!(": {}", unsafe {
                        std::ffi::CStr::from_ptr(message).to_string_lossy()
                    })
                }
            }
        }
        _ => String::new(),
    };
    Some(format!("{first}{value}"))
}

fn access_violation_detail(
    record: &windows_sys::Win32::System::Diagnostics::Debug::EXCEPTION_RECORD,
) -> String {
    if record.NumberParameters < 2 {
        return format!(
            " (access violation details unavailable: {} exception parameter(s))",
            record.NumberParameters
        );
    }

    let p = record.ExceptionInformation;
    let kind = match p[0] {
        0 => "read",
        1 => "write",
        _ => "execute",
    };
    format!(" ({kind} {:#x}: {})", p[1], memory_at(p[1]))
}

  unsafe fn report(what: &str, info: *const EXCEPTION_POINTERS, to_file: bool) {
    if info.is_null() {
        let text = format!("jaxe: {what}: null exception pointers\n");
        eprint!("{text}");
        if to_file {
            append_to_log(&text);
        }
        return;
    }
    let pointers = unsafe { &*info };
    if pointers.ExceptionRecord.is_null() || pointers.ContextRecord.is_null() {
        let text = format!("jaxe: {what}: exception record or context is null\n");
        eprint!("{text}");
        if to_file {
            append_to_log(&text);
        }
        return;
    }
    let (record, context) = unsafe { (&*pointers.ExceptionRecord, &*pointers.ContextRecord) };
    let code = record.ExceptionCode;
    let at = record.ExceptionAddress as usize;
    let p = record.ExceptionInformation;
    let detail = if code == EXCEPTION_ACCESS_VIOLATION {
        access_violation_detail(record)
    } else if code == CPP_EXCEPTION && record.NumberParameters >= 4 && p[0] == CPP_MAGIC {
        match unsafe { thrown(&p) } {
            Some(thrown) => format!(" (C++ {thrown} thrown)"),
            None => " (C++ exception metadata unavailable)".into(),
        }
    } else if code == EXCEPTION_ILLEGAL_INSTRUCTION || code == EXCEPTION_PRIV_INSTRUCTION {
        format!(" (code {})", unsafe { instruction_bytes(at) })
    } else {
        String::new()
    };
    let mut text = String::new();
    let mut line = |l: String| {
        eprintln!("{l}");
        text.push_str(&l);
        text.push('\n');
    };
    line(format!(
        "jaxe: {what} {:#010x} at {}{detail}",
        code as u32,
        locate(at)
    ));
    line(format!(
        "  rax {:#x} rbx {:#x} rcx {:#x} rdx {:#x} rsi {:#x} rdi {:#x} rsp {:#x} rbp {:#x}",
        context.Rax,
        context.Rbx,
        context.Rcx,
        context.Rdx,
        context.Rsi,
        context.Rdi,
        context.Rsp,
        context.Rbp
    ));
    line(format!(
        "  r8 {:#x} r9 {:#x} r10 {:#x} r11 {:#x} r12 {:#x} r13 {:#x} r14 {:#x} r15 {:#x}",
        context.R8,
        context.R9,
        context.R10,
        context.R11,
        context.R12,
        context.R13,
        context.R14,
        context.R15
    ));
    for (i, pc) in unwind(*context).into_iter().enumerate() {
        line(format!("  #{i:<2} {}", locate(pc as usize)));
    }
    if code as u32 == 0x8000_0003 {
        if let Some(index) = crate::tls::title_tls_index() {
            let array: usize;
            unsafe { std::arch::asm!("mov {}, gs:[0x58]", out(reg) array, options(nostack, readonly, preserves_flags)) };
            let block = if array == 0 { 0 } else { unsafe { ((array + index as usize * 8) as *const usize).read() } };
            if block != 0 {
                let words: Vec<String> =
                    (0x180..0x1D0).step_by(8).map(|at| format!("{:#x}", unsafe { ((block + at) as *const u64).read() })).collect();
                line(format!("  the title's thread-local block at {block:#x}, +0x180 to +0x1c8: {}", words.join(" ")));
                #[cfg(feature = "diagnostics")]
                line(crate::tls_watch::at_assertion(block));
            }
        }
    }
    if to_file {
        let said = title_output();
        eprint!("{said}");
        text.push_str(&said);
        append_to_log(&text);
    }
}

    pub(crate) fn unwind(context: CONTEXT) -> Vec<u64> {
    let (mut low, mut high) = (0, 0);
    unsafe { GetCurrentThreadStackLimits(&mut low, &mut high) };
    let mut frames = Vec::with_capacity(MAX_FRAMES);
    unwind_into(context, low, high, &mut frames);
    frames
}

 #[repr(C, align(16))]
pub(crate) struct Aligned16(pub(crate) CONTEXT);

   pub(crate) fn unwind_into(context: CONTEXT, low: usize, high: usize, frames: &mut Vec<u64>) {
    let mut aligned = Aligned16(context);
    let context = &mut aligned.0;
    frames.push(context.Rip);
    while frames.len() < MAX_FRAMES {
        let rsp = context.Rsp as usize;
        if rsp < low || rsp + 8 > high {
            break;
        }
        let mut image = 0;
        let entry = unsafe { RtlLookupFunctionEntry(context.Rip, &mut image, null_mut()) };
        if entry.is_null() {
            context.Rip = unsafe { (rsp as *const u64).read() };
            context.Rsp += 8;
        } else {
            let (mut data, mut frame) = (null_mut(), 0);
            unsafe {
                RtlVirtualUnwind(
                    UNW_FLAG_NHANDLER,
                    image,
                    context.Rip,
                    entry,
                    context,
                    &mut data,
                    &mut frame,
                    null_mut(),
                )
            };
        }
        if context.Rip == 0 {
            break;
        }
        frames.push(context.Rip);
    }
}

 pub fn locate(address: usize) -> String {
    module_of(address).unwrap_or_else(|| format!("{address:#x}"))
}

fn module_of(address: usize) -> Option<String> {
    let mut module: HMODULE = std::ptr::null_mut();
    let found = unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            address as *const u16,
            &mut module,
        )
    };
    if found == 0 {
        return None;
    }
    let mut path = [0u16; 260];
    let len = unsafe { GetModuleFileNameW(module, path.as_mut_ptr(), path.len() as u32) };
    let path = String::from_utf16_lossy(&path[..len as usize]);
    let name = path.rsplit('\\').next().unwrap_or(&path);
    Some(format!("{name}+{:#x}", address - module as usize))
}

     fn memory_at(address: usize) -> String {
    use windows_sys::Win32::System::Memory::{
        MEM_FREE, MEM_IMAGE, MEM_RESERVE, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE,
        PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY, PAGE_GUARD,
        PAGE_NOACCESS, PAGE_READONLY, PAGE_READWRITE, PAGE_WRITECOPY, VirtualQuery,
    };
    let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    let n = unsafe { VirtualQuery(address as *const _, &mut info, size_of_val(&info)) };
    if n == 0 {
        return "outside the address space".into();
    }
    let protect = match info.State {
        MEM_FREE => return "nothing mapped there".into(),
        MEM_RESERVE => return "reserved, never committed".into(),
        _ if info.Protect & PAGE_GUARD != 0 => return "a guard page".into(),
        _ => match info.Protect & 0xff {
            PAGE_NOACCESS => "no access".into(),
            PAGE_READONLY => "read-only".into(),
            PAGE_READWRITE => "read-write".into(),
            PAGE_WRITECOPY => "copy-on-write".into(),
            PAGE_EXECUTE => "execute-only".into(),
            PAGE_EXECUTE_READ => "read-execute".into(),
            PAGE_EXECUTE_READWRITE => "read-write-execute".into(),
            PAGE_EXECUTE_WRITECOPY => "copy-on-write, executable".into(),
            _ => format!("protection {:#x}", info.Protect),
        },
    };
    match module_of(address) {
        Some(module) if info.Type == MEM_IMAGE => format!("{protect}, in {module}"),
        _ => protect,
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_first_chance_faults_are_reported_in_full_a_few_times() {
        let repeats = Repeats::new();
        let said: Vec<Verdict> = (0..1100).map(|_| repeats.note(0x1000)).collect();
        assert!(said[..3].iter().all(|v| *v == Verdict::Full));
        assert_eq!(said[3], Verdict::Nothing);
        let counts: Vec<u32> = said.iter().filter_map(|v| if let Verdict::Count(n) = v { Some(*n) } else { None }).collect();
        assert_eq!(counts, [10, 100, 1000]);
        assert_eq!(repeats.note(0x2000), Verdict::Full);
    }

    #[test]
    fn faults_that_differ_are_counted_apart() {
        let av = EXCEPTION_ACCESS_VIOLATION;
        let probe = fault_key(av, 0x1_4043_7501, usize::MAX);
        assert_eq!(probe, fault_key(av, 0x1_4043_7501, usize::MAX));
        assert_ne!(probe, fault_key(av, 0x1_4043_7501, 0x10));
        assert_ne!(probe, fault_key(EXCEPTION_ILLEGAL_INSTRUCTION, 0x1_4043_7501, 0));
        assert_ne!(probe, fault_key(av, 0x1_4043_7502, usize::MAX));
        assert_ne!(fault_key(av, 0, 0), 0);
        assert_ne!(fault_key(0, 0, 0), 0);
        let repeats = Repeats::new();
        for _ in 0..3 {
            assert_eq!(repeats.note(fault_key(av, 0, 0)), Verdict::Full);
        }
        assert_eq!(repeats.note(fault_key(av, 0, 0)), Verdict::Nothing);
        assert_eq!(repeats.note(fault_key(av, 0x5000, 0x10)), Verdict::Full);
        for _ in 0..10 {
            assert_eq!(repeats.note(0), Verdict::Full);
        }
        for _ in 0..200 {
            repeats.note(probe);
        }
        assert_eq!(repeats.note(fault_key(av, 0x1_4043_7501, 0x28)), Verdict::Full);
    }

    #[test]
    fn a_full_table_reports_in_full() {
        let repeats = Repeats::new();
        for site in 1..=REPORT_SITES {
            assert_eq!(repeats.note(site * 16), Verdict::Full);
        }
        for _ in 0..10 {
            assert_eq!(repeats.note(0xdead_0000), Verdict::Full);
        }
    }

    #[repr(C, align(8))]
    struct ThrowStorage([u8; 128]);

    fn put_u32(storage: &mut ThrowStorage, offset: usize, value: u32) {
        unsafe {
            storage
                .0
                .as_mut_ptr()
                .add(offset)
                .cast::<u32>()
                .write_unaligned(value);
        }
    }

    #[test]
    fn access_violation_without_two_parameters_has_no_memory_detail() {
        let mut record: windows_sys::Win32::System::Diagnostics::Debug::EXCEPTION_RECORD =
            unsafe { std::mem::zeroed() };
        for count in [0, 1] {
            record.NumberParameters = count;
            assert_eq!(
                access_violation_detail(&record),
                format!(" (access violation details unavailable: {count} exception parameter(s))")
            );
        }
    }

    #[test]
    fn thrown_rejects_null_throw_metadata() {
        let parameters = [CPP_MAGIC, 0, 0, 0];
        assert_eq!(unsafe { thrown(&parameters) }, None);
    }

    #[test]
    fn thrown_rejects_empty_catchable_type_array() {
        let mut storage = ThrowStorage([0; 128]);
        let base = storage.0.as_mut_ptr() as usize;
        put_u32(&mut storage, 12, 32);  
        put_u32(&mut storage, 32, 0);  
        let parameters = [CPP_MAGIC, 0, base, base];

        assert_eq!(unsafe { thrown(&parameters) }, None);
    }

    #[test]
    fn thrown_handles_null_std_exception_object() {
        let mut storage = ThrowStorage([0; 128]);
        let base = storage.0.as_mut_ptr() as usize;
        put_u32(&mut storage, 12, 32);  
        put_u32(&mut storage, 32, 1);  
        put_u32(&mut storage, 36, 48);  
        put_u32(&mut storage, 52, 64);  
        let name = b".?AVexception@std@@\0";
        unsafe {
            std::ptr::copy_nonoverlapping(
                name.as_ptr(),
                storage.0.as_mut_ptr().add(80),
                name.len(),
            );
        }
        let parameters = [CPP_MAGIC, 0, base, base];

        assert_eq!(
            unsafe { thrown(&parameters) },
            Some(".?AVexception@std@@".into())
        );
    }
}


#[cfg(test)]
mod handler_tests {
    use super::*;

    #[test]
    fn handler_ignores_null_exception_pointers() {
        assert_eq!(
            unsafe { handler(std::ptr::null_mut()) },
            EXCEPTION_CONTINUE_SEARCH
        );
    }
}


#[cfg(test)]
mod handler_record_tests {
    use super::*;

    #[test]
    fn handler_ignores_missing_record_or_context() {
        let mut record: windows_sys::Win32::System::Diagnostics::Debug::EXCEPTION_RECORD =
            unsafe { std::mem::zeroed() };
        let mut context: CONTEXT =
            unsafe { std::mem::zeroed() };

        let mut pointers = EXCEPTION_POINTERS {
            ExceptionRecord: &mut record,
            ContextRecord: std::ptr::null_mut(),
        };
        assert_eq!(
            unsafe { handler(&mut pointers) },
            EXCEPTION_CONTINUE_SEARCH
        );

        pointers.ExceptionRecord = std::ptr::null_mut();
        pointers.ContextRecord = &mut context;
        assert_eq!(
            unsafe { handler(&mut pointers) },
            EXCEPTION_CONTINUE_SEARCH
        );
    }
}
