               use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};

use jaxe_loader::callhook::{self, Regs};

use crate::mousehook::VehicleSeat;

  const SITE: usize = 0x2a5_2f7d;
const TARGET: usize = 0x0bb_7840;
 const BEFORE_SITE: [u8; 3] = [0x45, 0x89, 0xE8];
   const V2_SITE: usize = 0x2a5_3064;
const V2_TARGET: usize = 0x2a5_30e0;
 const BEFORE_V2_SITE: [u8; 8] = [0x48, 0x8D, 0x54, 0x24, 0x58, 0x4D, 0x89, 0xE0];

    pub unsafe fn install(base: usize) -> bool {
    let before = unsafe { std::slice::from_raw_parts((base + SITE - BEFORE_SITE.len()) as *const u8, BEFORE_SITE.len()) };
    if before != BEFORE_SITE {
        tracing::warn!(found = ?before, "prompts: icon swap not placed: the code before 0x142a52f7d differs (another build?)");
        return false;
    }
    let before_v2 =
        unsafe { std::slice::from_raw_parts((base + V2_SITE - BEFORE_V2_SITE.len()) as *const u8, BEFORE_V2_SITE.len()) };
    if before_v2 == BEFORE_V2_SITE {
        match unsafe { callhook::redirect_call(base + V2_SITE, base + V2_TARGET, icon_given) } {
            Ok(()) => tracing::info!("prompts: icon swap placed for the world's prompts (InputIconV2)"),
            Err(e) => tracing::warn!(error = %e, "prompts: icon swap for the world's prompts not placed"),
        }
    } else {
        tracing::warn!(found = ?before_v2, "prompts: icon swap for the world's prompts not placed: the code before 0x142a53064 differs");
    }
    match unsafe { callhook::redirect_call(base + SITE, base + TARGET, icon_named) } {
        Ok(()) => {
            tracing::info!("prompts: icon swap placed (driver-seat keys shown live)");
            true
        }
        Err(e) => {
            tracing::warn!(error = %e, "prompts: icon swap not placed");
            false
        }
    }
}

 #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Context {
    OnFoot,
    Driving,
    Map,
}

fn context() -> Context {
    if crate::mousehook::is_map_active() {
        Context::Map
    } else if crate::mousehook::vehicle_seat() == VehicleSeat::Driver {
        Context::Driving
    } else {
        Context::OnFoot
    }
}

  fn swaps() -> &'static HashMap<u32, u32> {
    static SWAPS: OnceLock<HashMap<u32, u32>> = OnceLock::new();
    SWAPS.get_or_init(|| {
        let foot = jaxe_game::prompts::icon_labels(false);
        let driving = jaxe_game::prompts::icon_labels(true);
        let mut swaps = HashMap::new();
        let mut unmatched = Vec::new();
        for (number, label) in &driving {
            let Some((_, on_foot)) = foot.iter().find(|(n, _)| n == number) else { continue };
            if on_foot == label {
                continue;
            }
            match foot.iter().find(|(_, shown)| shown == label) {
                Some(&(other, _)) => {
                    swaps.insert(*number, other);
                }
                None => unmatched.push(format!("{number} {on_foot:?} -> {label:?}")),
            }
        }
        let mut listed: Vec<_> = swaps.iter().map(|(a, b)| format!("{a}->{b}")).collect();
        listed.sort();
        tracing::info!(
            swaps = listed.join(" "),
            no_icon_with_the_driving_key = unmatched.join("; "),
            "prompts: icon swaps for the driver seat"
        );
        swaps
    })
}

 fn swapped(asked: u32, way: &'static str) -> u32 {
    let context = context();
    let shown = match context {
        Context::Driving => swaps().get(&asked).copied().unwrap_or(asked),
        _ => asked,
    };
    static SEEN: Mutex<Option<HashSet<(u32, Context, &'static str)>>> = Mutex::new(None);
    let first =
        SEEN.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashSet::new).insert((asked, context, way));
    if first {
        tracing::info!(asked, shown, context = ?context, way, "prompts: icon asked for (first time in this context)");
    }
    shown
}

 unsafe extern "C" fn icon_named(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    let asked = regs.r8 as u32;
    let shown = swapped(asked, "class name");
    if shown != asked {
        regs.r8 = (regs.r8 & !0xFFFF_FFFF) | u64::from(shown);
    }
}

  unsafe extern "C" fn icon_given(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    let number = (regs.rdx as usize + 8) as *mut u32;
    if regs.rdx == 0 {
        return;
    }
    let asked = unsafe { number.read_unaligned() };
    let shown = swapped(asked, "InputIconV2");
    if shown != asked {
        unsafe { number.write_unaligned(shown) };
    }
}
