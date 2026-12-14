            use std::f32::consts::{PI, TAU};

 #[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Kin {
         pub t_ms: u32,
    pub pos: [f32; 3],
    pub vel: [f32; 3],
         pub heading: f32,
         pub mode: u8,
}

 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
         Walker,
         Car,
         CrowdPed,
         CrowdCar,
}

 #[derive(Debug, Clone, Copy, PartialEq)]
pub struct Policy {
         pub pos_m: f32,
         pub heading_rad: f32,
         pub vel_ms: f32,
         pub min_ms: u32,
         pub max_ms: u32,
         pub horizon_ms: u32,
              pub accel_max: f32,
    pub accel_fade_s: f32,
         pub yaw_rate_max: f32,
}

impl Policy {
    pub const fn of(kind: Kind) -> Policy {
        match kind {
            Kind::Walker => Policy { pos_m: 0.4, heading_rad: 0.35, vel_ms: 1.0, min_ms: 33, max_ms: 500, horizon_ms: 600, accel_max: 0.0, accel_fade_s: 0.0, yaw_rate_max: 0.0 },
            Kind::Car => Policy { pos_m: 0.8, heading_rad: 0.10, vel_ms: 2.0, min_ms: 33, max_ms: 400, horizon_ms: 600, accel_max: 12.0, accel_fade_s: 0.6, yaw_rate_max: 2.0 },
            Kind::CrowdPed => Policy { pos_m: 0.8, heading_rad: 0.35, vel_ms: 1.5, min_ms: 100, max_ms: 1000, horizon_ms: 1200, accel_max: 0.0, accel_fade_s: 0.0, yaw_rate_max: 0.0 },
            Kind::CrowdCar => Policy { pos_m: 1.0, heading_rad: 0.12, vel_ms: 2.0, min_ms: 100, max_ms: 700, horizon_ms: 1000, accel_max: 8.0, accel_fade_s: 0.6, yaw_rate_max: 1.5 },
        }
    }

                        pub fn at_distance(self, dist_m: f32) -> Policy {
        let scale = (1.0 + dist_m.max(0.0) / FAR_M).min(FAR_MAX_SCALE);
        Policy { pos_m: self.pos_m * scale, heading_rad: self.heading_rad * scale, ..self }
    }
}

 pub const FAR_M: f32 = 40.0;
pub const FAR_MAX_SCALE: f32 = 2.0;

 #[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Track {
    pub last: Option<Kin>,
    pub prev: Option<Kin>,
}

impl Track {
              pub fn accept(&mut self, kin: Kin) {
        if let Some(last) = self.last {
            if dt_ms(last.t_ms, kin.t_ms) <= 0 {
                return;
            }
        }
        self.prev = self.last;
        self.last = Some(kin);
    }

    pub fn clear(&mut self) {
        *self = Track::default();
    }

         pub fn predict(&self, policy: &Policy, t_ms: u32) -> Option<Kin> {
        Some(predict(policy, self.prev.as_ref(), self.last.as_ref()?, t_ms))
    }
}

 pub fn dt_ms(a: u32, b: u32) -> i32 {
    b.wrapping_sub(a) as i32
}

fn norm(v: [f32; 3]) -> f32 {
    v.iter().map(|x| x * x).sum::<f32>().sqrt()
}

 pub fn angle_diff(a: f32, b: f32) -> f32 {
    (b - a + PI).rem_euclid(TAU) - PI
}

     pub fn predict(policy: &Policy, prev: Option<&Kin>, last: &Kin, t_ms: u32) -> Kin {
    let ahead = dt_ms(last.t_ms, t_ms).clamp(0, policy.horizon_ms as i32);
    let t = ahead as f32 / 1000.0;
    let mut out = Kin { t_ms: last.t_ms.wrapping_add(ahead as u32), ..*last };
    let (mut acc, mut yaw_rate) = ([0.0f32; 3], 0.0f32);
    if let Some(prev) = prev {
        let dt = dt_ms(prev.t_ms, last.t_ms) as f32 / 1000.0;
        if (0.01..=0.6).contains(&dt) {
            if policy.accel_max > 0.0 {
                acc = std::array::from_fn(|i| (last.vel[i] - prev.vel[i]) / dt);
                let size = norm(acc);
                if size > policy.accel_max {
                    acc = acc.map(|v| v * policy.accel_max / size);
                }
            }
            if policy.yaw_rate_max > 0.0 {
                yaw_rate = (angle_diff(prev.heading, last.heading) / dt).clamp(-policy.yaw_rate_max, policy.yaw_rate_max);
            }
        }
    }
    let fade = policy.accel_fade_s.max(1e-3);
    let along = |s: f32| -> (f32, f32) {
        let se = s.min(fade);
        let v = se - se * se / (2.0 * fade);
        let p = se * se / 2.0 - se * se * se / (6.0 * fade);
        (v, p + v_after(v, s - se))
    };
    fn v_after(v: f32, extra: f32) -> f32 {
        v * extra.max(0.0)
    }
    let speed = norm(last.vel);
    let mut s = t;
    if speed > 0.01 && norm(acc) > 0.0 {
        let a_along = (0..3).map(|i| acc[i] * last.vel[i]).sum::<f32>() / speed;
        let (v_gain, _) = along(t);
        if a_along < 0.0 && speed + a_along * v_gain < 0.0 {
            let (mut lo, mut hi) = (0.0f32, t);
            for _ in 0..24 {
                let mid = 0.5 * (lo + hi);
                if speed + a_along * along(mid).0 > 0.0 { lo = mid } else { hi = mid }
            }
            s = lo;
            out.vel = [0.0; 3];
            let (_, p) = along(s);
            for i in 0..3 {
                out.pos[i] = last.pos[i] + last.vel[i] * s + acc[i] * p;
            }
            out.heading = wrap(last.heading + yaw_rate * t);
            return out;
        }
    }
    let (v_gain, p_gain) = along(s);
    for i in 0..3 {
        out.pos[i] = last.pos[i] + last.vel[i] * s + acc[i] * p_gain;
        out.vel[i] = last.vel[i] + acc[i] * v_gain;
    }
    out.heading = wrap(last.heading + yaw_rate * t);
    out
}

fn wrap(a: f32) -> f32 {
    angle_diff(0.0, a)
}

 #[derive(Debug, Clone, Copy, PartialEq)]
pub struct Error {
    pub pos_m: f32,
    pub heading_rad: f32,
    pub vel_ms: f32,
}

pub fn error(predicted: &Kin, truth: &Kin) -> Error {
    Error {
        pos_m: norm(std::array::from_fn(|i| predicted.pos[i] - truth.pos[i])),
        heading_rad: angle_diff(predicted.heading, truth.heading).abs(),
        vel_ms: norm(std::array::from_fn(|i| predicted.vel[i] - truth.vel[i])),
    }
}

 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    First,
    Mode,
    Keyframe,
    Place,
    Heading,
    Velocity,
}

  pub fn decide(policy: &Policy, sent: &Track, now: &Kin) -> Option<Why> {
    let Some(last) = sent.last else { return Some(Why::First) };
    let since = dt_ms(last.t_ms, now.t_ms);
    if since < 0 {
        return Some(Why::Keyframe);  
    }
    let since = since as u32;
    if since < policy.min_ms {
        return None;
    }
    if now.mode != last.mode {
        return Some(Why::Mode);
    }
    if since >= policy.max_ms {
        return Some(Why::Keyframe);
    }
    let e = error(&predict(policy, sent.prev.as_ref(), &last, now.t_ms), now);
    if e.pos_m > policy.pos_m {
        Some(Why::Place)
    } else if e.heading_rad > policy.heading_rad {
        Some(Why::Heading)
    } else if e.vel_ms > policy.vel_ms {
        Some(Why::Velocity)
    } else {
        None
    }
}

  pub fn should_send(policy: &Policy, last_sent: &Track, now_state: &Kin, now_ms: u32) -> bool {
    decide(policy, last_sent, &Kin { t_ms: now_ms, ..*now_state }).is_some()
}

   pub fn quantise(k: &Kin) -> Kin {
    let q = |v: f32, step: f32| (v / step).round() * step;
    Kin {
        t_ms: k.t_ms,
        pos: k.pos.map(|v| q(v, 0.01)),
        vel: k.vel.map(|v| q(v, 1.0 / 16.0)),
        heading: wrap(q(k.heading, TAU / 4096.0)),
        mode: k.mode,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kin(t_ms: u32, x: f32, vx: f32) -> Kin {
        Kin { t_ms, pos: [x, 0.0, 0.0], vel: [vx, 0.0, 0.0], ..Default::default() }
    }

    fn walker() -> Policy {
        Policy::of(Kind::Walker)
    }

         fn run(policy: &Policy, secs: u32, truth: impl Fn(u32) -> Kin) -> (u32, f32) {
        let mut sent = Track::default();
        let (mut n, mut worst) = (0, 0.0f32);
        for t in (0..secs * 1000).step_by(33) {
            let now = truth(t);
            if should_send(policy, &sent, &now, t) {
                sent.accept(quantise(&now));
                n += 1;
            }
            if let Some(shown) = sent.predict(policy, t) {
                worst = worst.max(error(&shown, &now).pos_m);
            }
        }
        (n, worst)
    }

    #[test]
    fn the_first_look_is_sent() {
        assert_eq!(decide(&walker(), &Track::default(), &kin(0, 0.0, 0.0)), Some(Why::First));
    }

    #[test]
    fn steady_walking_is_sent_only_as_a_keyframe() {
        let (n, worst) = run(&walker(), 10, |t| kin(t, 2.0 * t as f32 / 1000.0, 2.0));
        assert!((19..=22).contains(&n), "{n}");
        assert!(worst < 0.05, "{worst}");
    }

    #[test]
    fn standing_still_is_sent_only_as_a_keyframe() {
        let (n, _) = run(&walker(), 10, |t| kin(t, 5.0, 0.0));
        assert!((19..=22).contains(&n), "{n}");
    }

    #[test]
    fn a_turn_is_sent_and_the_error_stays_in_bounds() {
        let circle = |t: u32| {
            let a = 2.0 / 1.5 * t as f32 / 1000.0;
            Kin { t_ms: t, pos: [1.5 * a.sin(), 1.5 * (1.0 - a.cos()), 0.0], vel: [2.0 * a.cos(), 2.0 * a.sin(), 0.0], heading: a, mode: 1 }
        };
        let (n, worst) = run(&walker(), 10, circle);
        assert!(n > 25 && n < 300, "{n}");  
        assert!(worst < walker().pos_m + 0.3, "{worst}");
    }

    #[test]
    fn a_stop_is_sent_at_once() {
        let mut sent = Track::default();
        sent.accept(kin(0, 0.0, 2.0));
        let stopped = |t: u32| kin(t, 1.0, 0.0);
        let first = (34..500u32).step_by(33).find(|&t| should_send(&walker(), &sent, &stopped(t), t));
        assert!(first.is_some_and(|t| t <= 300), "{first:?}");
    }

    #[test]
    fn a_change_of_mode_is_sent_at_once_but_not_faster_than_the_rate() {
        let mut sent = Track::default();
        sent.accept(Kin { mode: 1, ..kin(0, 0.0, 0.0) });
        let now = Kin { mode: 2, ..kin(0, 0.0, 0.0) };
        assert!(!should_send(&walker(), &sent, &now, 10));  
        assert!(should_send(&walker(), &sent, &now, 40));
    }

    #[test]
    fn the_keyframe_comes_after_max_even_when_exact() {
        let mut sent = Track::default();
        sent.accept(kin(0, 0.0, 0.0));
        let p = walker();
        assert!(!should_send(&p, &sent, &kin(0, 0.0, 0.0), p.max_ms - 1));
        assert!(should_send(&p, &sent, &kin(0, 0.0, 0.0), p.max_ms));
    }

    #[test]
    fn the_clock_wraps() {
        let mut sent = Track::default();
        sent.accept(kin(u32::MAX - 100, 0.0, 10.0));
        let p = walker();
        let shown = sent.predict(&p, 99).unwrap();  
        assert!((shown.pos[0] - 2.0).abs() < 1e-3, "{shown:?}");
        assert!(!should_send(&p, &sent, &kin(0, 2.0, 10.0), 99));
    }

    #[test]
    fn an_old_update_is_not_taken_by_the_track() {
        let mut t = Track::default();
        t.accept(kin(100, 1.0, 0.0));
        t.accept(kin(50, 9.0, 0.0));
        t.accept(kin(100, 9.0, 0.0));
        assert_eq!(t.last.unwrap().pos[0], 1.0);
        assert!(t.prev.is_none());
    }

    #[test]
    fn the_prediction_stands_after_the_horizon() {
        let p = walker();
        let at = |ms| predict(&p, None, &kin(0, 0.0, 2.0), ms).pos[0];
        assert!((at(300) - 0.6).abs() < 1e-4);
        assert!((at(5000) - 1.2).abs() < 1e-4);  
    }

    #[test]
    fn a_car_accelerates_on_then_the_acceleration_fades() {
        let p = Policy::of(Kind::Car);
        let (a, b) = (kin(0, 0.0, 10.0), kin(100, 1.05, 10.5));  
        let near = predict(&p, Some(&a), &b, 200);  
        let line = 1.05 + 10.5 * 0.1;
        assert!(near.pos[0] > line && near.pos[0] < line + 0.5 * 5.0 * 0.01 + 1e-4, "{near:?}");
        let late = predict(&p, Some(&a), &b, 100 + 600);
        assert!((late.vel[0] - 12.0).abs() < 1e-3, "{late:?}");
    }

    #[test]
    fn a_braking_car_stops_and_does_not_reverse() {
        let p = Policy::of(Kind::Car);
        let (a, b) = (kin(0, 0.0, 4.0), kin(100, 0.3, 2.0));  
        let s = predict(&p, Some(&a), &b, 100 + 500);
        assert_eq!(s.vel, [0.0; 3]);
        assert!(s.pos[0] > 0.3 && s.pos[0] < 0.6, "{s:?}");
        let later = predict(&p, Some(&a), &b, 100 + 600);
        assert!((later.pos[0] - s.pos[0]).abs() < 0.02);
    }

    #[test]
    fn a_car_turn_is_followed_by_the_yaw_rate() {
        let p = Policy::of(Kind::Car);
        let a = Kin { heading: 0.0, ..kin(0, 0.0, 10.0) };
        let b = Kin { heading: 0.1, ..kin(100, 1.0, 10.0) };  
        let s = predict(&p, Some(&a), &b, 300);
        assert!((s.heading - 0.3).abs() < 1e-3, "{}", s.heading);
        let a = Kin { heading: 3.1, ..a };
        let b = Kin { heading: -3.0832, ..b };  
        let s = predict(&p, Some(&a), &b, 200);
        assert!(angle_diff(s.heading, -3.0832 + 0.1).abs() < 1e-3, "{}", s.heading);
    }

    #[test]
    fn a_car_in_a_slalom_stays_within_its_threshold_with_fewer_sends() {
        let p = Policy::of(Kind::Car);
        let truth = |t: u32| {
            let s = t as f32 / 1000.0;
            Kin { t_ms: t, pos: [15.0 * s, 3.0 * s.sin(), 0.0], vel: [15.0, 3.0 * s.cos(), 0.0], heading: (3.0 * s.cos() / 15.0).atan(), mode: 1 }
        };
        let (n, worst) = run(&p, 20, truth);
        assert!(n < 20 * 30 / 2, "{n}");  
        assert!(worst < p.pos_m + 0.6, "{worst}");
    }

    #[test]
    fn farther_from_the_player_is_looser() {
        let near = Policy::of(Kind::CrowdPed);
        let far = near.at_distance(40.0);
        assert!((far.pos_m - 2.0 * near.pos_m).abs() < 1e-5);
        assert_eq!(far.vel_ms, near.vel_ms);
        assert_eq!(near.at_distance(0.0), near);
        assert_eq!(near.at_distance(1e6).pos_m, near.pos_m * FAR_MAX_SCALE);
        assert_eq!(far.max_ms, near.max_ms);
    }

    #[test]
    fn quantising_is_stable_and_small() {
        let k = Kin { t_ms: 5, pos: [123.4567, -8.9, 30.001], vel: [3.14159, 0.0, -1.0], heading: 3.14, mode: 2 };
        let q = quantise(&k);
        assert_eq!(quantise(&q), q);
        let e = error(&q, &k);
        assert!(e.pos_m < 0.01 && e.vel_ms < 0.06 && e.heading_rad < 0.002, "{e:?}");
    }

    #[test]
    fn the_sender_and_receiver_tracks_agree() {
        let p = Policy::of(Kind::Car);
        let (mut tx, mut rx) = (Track::default(), Track::default());
        for t in (0..3000u32).step_by(33) {
            let now = kin(t, (t as f32 / 1000.0).powi(2), 2.0 * t as f32 / 1000.0);
            if should_send(&p, &tx, &now, t) {
                let q = quantise(&Kin { t_ms: t, ..now });
                tx.accept(q);
                rx.accept(q);
            }
            assert_eq!(tx.predict(&p, t), rx.predict(&p, t));
        }
    }
}
