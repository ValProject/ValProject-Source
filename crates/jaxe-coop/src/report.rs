        use crate::clock::ahead_s;
use crate::session::Role;
use crate::ui::Check;

  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum F {
         ClockS,
    WeatherPrev,
    WeatherNext,
         BlendPermille,
         TicksX10,
    FramesX10,
         TickWorstUs,
         InWorld,
    InVehicle,
         ApartM,
         GhostLive,
    GhostMeanCm,
    GhostWorstCm,
         CarLive,
    CarMeanCm,
    CarWorstCm,
    CarSnaps,
         Sharing,
              CrowdHeard,
    CrowdLive,
    CrowdWithin1m,
    CrowdMeanCm,
    CrowdWorstCm,
         CrowdMade,
    CrowdFailed,
         LooksKnown,
    LooksRight,
    LooksWrong,
         OutfitsKnown,
    OutfitsRight,
    OutfitsWrong,
         PoolParked,
    PoolReused,
    Adopted,
         LostPermille,
    RttMs,
         Count,
}

pub const N: usize = F::Count as usize;

 pub const NAMES: [&str; N] = [
    "clock_s", "weather_prev", "weather_next", "blend_permille", "ticks_x10", "frames_x10", "tick_worst_us", "in_world",
    "in_vehicle", "apart_m", "ghost_live", "ghost_mean_cm", "ghost_worst_cm", "car_live", "car_mean_cm", "car_worst_cm",
    "car_snaps", "sharing", "crowd_heard", "crowd_live", "crowd_within_1m", "crowd_mean_cm", "crowd_worst_cm", "crowd_made",
    "crowd_failed", "looks_known", "looks_right", "looks_wrong", "outfits_known", "outfits_right", "outfits_wrong",
    "pool_parked", "pool_reused", "adopted", "lost_permille", "rtt_ms",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Report {
         pub t_ms: u32,
    pub values: [i32; N],
}

impl Default for Report {
    fn default() -> Self {
        Self { t_ms: 0, values: [0; N] }
    }
}

impl Report {
    pub fn get(&self, f: F) -> i32 {
        self.values[f as usize]
    }

    pub fn set(&mut self, f: F, value: i64) {
        self.values[f as usize] = value.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
    }

         pub fn main_weather(&self) -> u32 {
        (if self.get(F::BlendPermille) < 500 { self.get(F::WeatherPrev) } else { self.get(F::WeatherNext) }) as u32
    }

         pub fn json(&self) -> String {
        let parts: Vec<String> = NAMES.iter().zip(self.values).map(|(name, v)| format!("\"{name}\":{v}")).collect();
        parts.join(",")
    }
}

 pub const CLOCK_OK_S: i32 = 16;
 pub const PLAYER_OK_CM: i32 = 100;
pub const PLAYER_WORST_OK_CM: i32 = 400;
 pub const CAR_OK_CM: i32 = 150;
pub const CAR_WORST_OK_CM: i32 = 600;
 pub const CROWD_OK_PERCENT: i32 = 80;
 pub const LOSS_OK_PERMILLE: i32 = 20;

fn metres(cm: i32) -> String {
    format!("{:.1} m", f64::from(cm) / 100.0)
}

fn check(name: &str, ok: bool, detail: String) -> Check {
    Check { name: name.to_owned(), ok, detail }
}

  pub fn checks(role: Role, own: &Report, peer: &Report) -> Vec<Check> {
    let mut out = Vec::new();
    let (host, guest) = if role == Role::Host { (own, peer) } else { (peer, own) };
    let both_in = own.get(F::InWorld) == 1 && peer.get(F::InWorld) == 1;

    let lost = own.get(F::LostPermille).max(peer.get(F::LostPermille));
    let detail = format!("{:.1}% lost, {} ms", f64::from(lost) / 10.0, own.get(F::RttMs));
    out.push(check("link", lost <= LOSS_OK_PERMILLE, detail));

    if both_in {
        let apart = ahead_s(guest.get(F::ClockS), host.get(F::ClockS));
        out.push(check("clock", apart.abs() <= CLOCK_OK_S, format!("guest {apart:+} s")));

        let same = host.main_weather() == guest.main_weather();
        let detail = if same { format!("{:#x}", host.main_weather()) } else { format!("host {:#x}, guest {:#x}", host.main_weather(), guest.main_weather()) };
        out.push(check("weather", same, detail));
    }

    let near = own.get(F::ApartM) >= 0 && own.get(F::ApartM) < 300;
    if both_in && near {
        for (name, shows) in [("you there", peer), ("them here", own)] {
            if shows.get(F::GhostLive) == 1 {
                let (mean, worst) = (shows.get(F::GhostMeanCm), shows.get(F::GhostWorstCm));
                let ok = mean <= PLAYER_OK_CM && worst <= PLAYER_WORST_OK_CM;
                out.push(check(name, ok, format!("{} off, {} worst", metres(mean), metres(worst))));
            } else {
                out.push(check(name, false, "not shown".to_owned()));
            }
        }
        for (name, rides, shows) in [("your car there", own, peer), ("their car here", peer, own)] {
            if rides.get(F::InVehicle) != 1 {
                continue;
            }
            if shows.get(F::CarLive) == 1 {
                let (mean, worst) = (shows.get(F::CarMeanCm), shows.get(F::CarWorstCm));
                let ok = mean <= CAR_OK_CM && worst <= CAR_WORST_OK_CM && shows.get(F::CarSnaps) == 0;
                out.push(check(name, ok, format!("{} off, {} worst, placed {}", metres(mean), metres(worst), shows.get(F::CarSnaps))));
            } else {
                out.push(check(name, false, "not shown".to_owned()));
            }
        }
    }

    if host.get(F::Sharing) == 1 && guest.get(F::Sharing) == 1 {
        let (sent, heard, live, within) = (host.get(F::CrowdHeard), guest.get(F::CrowdHeard), guest.get(F::CrowdLive), guest.get(F::CrowdWithin1m));
        let ok = live * 100 >= heard.max(sent) * CROWD_OK_PERCENT && within * 100 >= live * CROWD_OK_PERCENT;
        let detail = format!("{live} of {} shown, {within} within 1 m, {} worst", heard.max(sent), metres(guest.get(F::CrowdWorstCm)));
        out.push(check("crowd", ok, detail));

        let (known, right, wrong) = (guest.get(F::LooksKnown), guest.get(F::LooksRight), guest.get(F::LooksWrong));
        if known > 0 {
            out.push(check("vehicle looks", wrong == 0, format!("{right} right, {wrong} wrong of {known}")));
        }
        let (known, right, wrong) = (guest.get(F::OutfitsKnown), guest.get(F::OutfitsRight), guest.get(F::OutfitsWrong));
        if known > 0 {
            out.push(check("outfits", wrong == 0, format!("{right} right, {wrong} wrong of {known}")));
        }
    } else if both_in && near && own.get(F::ApartM) < 80 {
        out.push(check("crowd", false, "not shared though the players are near".to_owned()));
    }
    out
}

 pub fn line(checks: &[Check]) -> String {
    let parts: Vec<String> = checks.iter().map(|c| format!("{} {} ({})", c.name, if c.ok { "ok" } else { "WRONG" }, c.detail)).collect();
    parts.join(" | ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn in_world(pairs: &[(F, i64)]) -> Report {
        let mut r = Report::default();
        r.set(F::InWorld, 1);
        r.set(F::ApartM, 10);
        r.set(F::GhostLive, 1);
        for &(f, v) in pairs {
            r.set(f, v);
        }
        r
    }

    fn find<'a>(checks: &'a [Check], name: &str) -> Option<&'a Check> {
        checks.iter().find(|c| c.name == name)
    }

    #[test]
    fn the_names_are_as_many_as_the_numbers_and_all_differ() {
        assert_eq!(NAMES.len(), N);
        let mut names = NAMES.to_vec();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), N);
        assert!(Report::default().json().starts_with("\"clock_s\":0,\"weather_prev\":0"));
    }

    #[test]
    fn two_games_that_agree_pass_every_check() {
        let host = in_world(&[(F::ClockS, 72_000), (F::WeatherPrev, 5), (F::Sharing, 1), (F::CrowdHeard, 40), (F::GhostMeanCm, 30)]);
        let guest = in_world(&[
            (F::ClockS, 72_006),
            (F::WeatherPrev, 5),
            (F::Sharing, 1),
            (F::CrowdHeard, 40),
            (F::CrowdLive, 38),
            (F::CrowdWithin1m, 36),
            (F::LooksKnown, 20),
            (F::LooksRight, 19),
            (F::OutfitsKnown, 12),
            (F::OutfitsRight, 12),
        ]);
        for role in [Role::Host, Role::Guest] {
            let (own, peer) = if role == Role::Host { (&host, &guest) } else { (&guest, &host) };
            let checks = checks(role, own, peer);
            assert!(checks.iter().all(|c| c.ok), "{}", line(&checks));
            let names: Vec<&str> = checks.iter().map(|c| c.name.as_str()).collect();
            assert_eq!(names, ["link", "clock", "weather", "you there", "them here", "crowd", "vehicle looks", "outfits"]);
        }
    }

    #[test]
    fn what_was_seen_wrong_by_eye_is_said_wrong() {
        let host = in_world(&[(F::ClockS, 86_390), (F::WeatherPrev, 5), (F::Sharing, 1), (F::CrowdHeard, 40), (F::InVehicle, 1)]);
        let guest = in_world(&[
            (F::ClockS, 110),
            (F::WeatherPrev, 6),
            (F::Sharing, 1),
            (F::CrowdHeard, 40),
            (F::CrowdLive, 20),
            (F::CrowdWithin1m, 20),
            (F::LooksKnown, 10),
            (F::LooksWrong, 1),
            (F::OutfitsKnown, 8),
            (F::OutfitsWrong, 3),
            (F::CarLive, 1),
            (F::CarMeanCm, 90),
            (F::CarWorstCm, 250),
            (F::CarSnaps, 2),
            (F::LostPermille, 170),
        ]);
        let checks = checks(Role::Host, &host, &guest);
        for name in ["link", "clock", "weather", "crowd", "vehicle looks", "outfits", "your car there"] {
            assert!(find(&checks, name).is_some_and(|c| !c.ok), "{name}: {}", line(&checks));
        }
        assert_eq!(find(&checks, "clock").map(|c| c.detail.as_str()), Some("guest +120 s"));
        assert!(find(&checks, "you there").is_some_and(|c| c.ok));
        assert!(line(&checks).contains("clock WRONG (guest +120 s)"));
    }

    #[test]
    fn what_cannot_be_judged_has_no_check() {
        let host = in_world(&[(F::ApartM, 4600), (F::GhostLive, 0)]);
        let guest = in_world(&[(F::ApartM, 4600), (F::GhostLive, 0)]);
        let names: Vec<String> = checks(Role::Guest, &guest, &host).into_iter().map(|c| c.name).collect();
        assert_eq!(names, ["link", "clock", "weather"]);
        let near = in_world(&[]);
        assert!(find(&checks(Role::Host, &near, &near), "crowd").is_some_and(|c| !c.ok));
        assert_eq!(checks(Role::Host, &near, &Report::default()).len(), 1);
    }
}
