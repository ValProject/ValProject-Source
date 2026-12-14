 use crate::config::Puppet;
use crate::proto::{CarInput, MOVE_RUN, MOVE_SPRINT, MOVE_VEHICLE, MOVE_WALK, WorldState};
use crate::smooth::Sample;

 pub const SNAP_FAR_M: f32 = 32.0;
 pub const SNAP_HIDDEN_M: f32 = 8.0;
 pub const STAND_WITHIN_M: f32 = 0.6;
 pub const STILL_BELOW: f32 = 0.3;
 pub const TASK_EVERY_MS: u64 = 150;
 const LEAD_S: f32 = 0.5;
  const CATCH_UP_FROM_M: f32 = 0.5;
const CATCH_UP_GAIN: f32 = 0.7;
  const STUCK_MOVED_M: f32 = 0.3;
const STUCK_MS: u64 = 1500;
const STUCK_OFF_M: f32 = 1.5;
   const BEHIND_M: f32 = 3.0;
const BEHIND_MS: u64 = 2500;
 const TURN_BEYOND: f32 = 0.5236;
const TURN_EVERY_MS: u64 = 1000;
  pub const CAR_GAIN: f32 = 4.0;
 pub const CAR_PULL_MAX: f32 = 15.0;
 pub const CAR_SNAP_M: f32 = 6.0;
pub const CAR_SNAP_S: f32 = 0.3;
 pub const CAR_SNAP_SEEN_M: f32 = 15.0;
 pub const CAR_STUCK_M: f32 = 5.0;
pub const CAR_STUCK_MS: u64 = 1000;
 pub const CAR_STUCK_SEEN_MS: u64 = 4000;
 const CAR_YAW_TAU_S: f32 = 0.08;
   const CAR_LEAD_S: f32 = 1.0;
const CAR_LEAD_MIN_M: f32 = 4.0;
pub const CAR_TASK_MS: u64 = 300;
pub const CAR_NUDGE_M: f32 = 1.5;
 pub const CAR_STOPPED: f32 = 0.5;

  pub fn car_lead(pos: [f32; 3], vel: [f32; 3], heading: f32) -> [f32; 3] {
    let speed = (vel[0].powi(2) + vel[1].powi(2)).sqrt();
    let (dir, run) = if speed > CAR_STOPPED {
        ([vel[0] / speed, vel[1] / speed], (speed * CAR_LEAD_S).max(CAR_LEAD_MIN_M))
    } else {
        ([-heading.sin(), heading.cos()], CAR_LEAD_MIN_M)
    };
    [pos[0] + dir[0] * run, pos[1] + dir[1] * run, pos[2] + vel[2] * CAR_LEAD_S]
}

 pub fn car_snaps(off: f32, speed: f32) -> bool {
    off > CAR_SNAP_M.max(CAR_SNAP_S * speed)
}

   pub fn car_velocity(target: [f32; 3], target_vel: [f32; 3], at: [f32; 3], current_vel: [f32; 3]) -> [f32; 3] {
    let mut pull: [f32; 3] = std::array::from_fn(|i| (target[i] - at[i]) * CAR_GAIN);
    let size = pull.iter().map(|v| v * v).sum::<f32>().sqrt();
    if size > CAR_PULL_MAX {
        pull = pull.map(|v| v * CAR_PULL_MAX / size);
    }
    let mut v: [f32; 3] = std::array::from_fn(|i| target_vel[i] + pull[i]);
    if (target[2] - at[2]).abs() < 1.0 {
        v[2] = current_vel[2];
    }
    v
}

  pub const CAR_SETTLE_M: f32 = 3.0;
 pub const CAR_TURN_FROM: f32 = 2.0;
  pub const CAR_TILT_FROM: f32 = 0.5;
  pub const CAR_SETTLED_M: f32 = 0.4;
pub const CAR_SETTLED_MS: u64 = 2000;
 const CAR_GLIDE_MAX: f32 = 2.0;
const CAR_GLIDE_FROM: f32 = 1.5;
 const CAR_GLIDE_GAIN: f32 = 0.8;
   const CAR_BRAKE_DECEL: f32 = 6.0;
 const CAR_NUDGE_UNTIL_M: f32 = 0.5;

    pub fn car_command(target: [f32; 3], target_vel: [f32; 3], at: [f32; 3], current_vel: [f32; 3], nudging: bool) -> (Option<[f32; 3]>, bool) {
    let off = distance(target, at);
    let speed = (target_vel[0].powi(2) + target_vel[1].powi(2)).sqrt();
    if speed < CAR_STOPPED {
        let rolling = (current_vel[0].powi(2) + current_vel[1].powi(2)).sqrt();
        let d = [target[0] - at[0], target[1] - at[1]];
        let level = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
        if rolling >= CAR_GLIDE_FROM {
            let toward = (current_vel[0] * d[0] + current_vel[1] * d[1]) / level;
            let speed = if toward > 0.0 { rolling.min((2.0 * CAR_BRAKE_DECEL * level).sqrt()) } else { rolling * 0.5 };
            let k = if toward > 0.0 { speed / level } else { 0.0 };
            let v = if toward > 0.0 {
                [d[0] * k, d[1] * k, current_vel[2]]
            } else {
                [current_vel[0] * 0.5, current_vel[1] * 0.5, current_vel[2]]
            };
            return (Some(v), true);
        }
        if off <= CAR_SETTLE_M {
            return (None, false);
        }
        let k = (level * CAR_GLIDE_GAIN).min(CAR_GLIDE_MAX) / level;
        let v = [d[0] * k, d[1] * k, current_vel[2]];
        return (Some(v), true);
    }
    let nudging = if nudging { off > CAR_NUDGE_UNTIL_M } else { off > CAR_NUDGE_M };
    if !nudging {
        return (None, false);
    }
    let cap = CAR_PULL_MAX.min(3.0 + 0.5 * speed);
    let mut pull: [f32; 3] = std::array::from_fn(|i| (target[i] - at[i]) * CAR_GAIN);
    let size = pull.iter().map(|v| v * v).sum::<f32>().sqrt();
    if size > cap {
        pull = pull.map(|v| v * cap / size);
    }
    let mut v: [f32; 3] = std::array::from_fn(|i| target_vel[i] + pull[i]);
    let forward = [target_vel[0] / speed, target_vel[1] / speed];
    let along = v[0] * forward[0] + v[1] * forward[1];
    if along < 0.0 {
        v[0] -= forward[0] * along;
        v[1] -= forward[1] * along;
    }
    if (target[2] - at[2]).abs() < 1.0 {
        v[2] = current_vel[2];
    }
    (Some(v), true)
}

  const INPUT_STEER_PER_RAD: f32 = 1.0;
const INPUT_STEER_PER_M: f32 = 0.15;
const INPUT_STEER_MAX: f32 = 0.5;
 const INPUT_THROTTLE_PER_M: f32 = 0.15;
const INPUT_THROTTLE_MAX: f32 = 0.5;
 const INPUT_AHEAD_M: f32 = 1.0;

    pub fn car_input_toward(input: CarInput, target: [f32; 3], target_heading: f32, at: [f32; 3], heading: f32) -> CarInput {
    use std::f32::consts::{PI, TAU};
    let apart = (target_heading - heading + PI).rem_euclid(TAU) - PI;
    let rel = [target[0] - at[0], target[1] - at[1]];
    let forward = [-heading.sin(), heading.cos()];
    let left = [-heading.cos(), -heading.sin()];
    let along = rel[0] * forward[0] + rel[1] * forward[1];
    let side = rel[0] * left[0] + rel[1] * left[1];
    let bend = (apart * INPUT_STEER_PER_RAD + side * INPUT_STEER_PER_M).clamp(-INPUT_STEER_MAX, INPUT_STEER_MAX);
    let mut out = input;
    out.steer = (input.steer + bend).clamp(-1.0, 1.0);
    if input.brake == 0.0 && input.throttle > 0.0 {
        if along > 0.0 {
            out.throttle = (input.throttle + (along * INPUT_THROTTLE_PER_M).min(INPUT_THROTTLE_MAX)).min(1.0);
        } else if along < -INPUT_AHEAD_M {
            out.throttle = input.throttle * (1.0 - ((-along - INPUT_AHEAD_M) * INPUT_THROTTLE_PER_M).min(1.0));
        }
    }
    out
}

 pub const CAR_HEADING_FREE: f32 = 0.05;

 pub fn car_yaw(yaw: f32, target: f32, dt_s: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let diff = (target - yaw + PI).rem_euclid(TAU) - PI;
    yaw + diff * (1.0 - (-dt_s.max(0.0) / CAR_YAW_TAU_S).exp())
}

   pub const CLOCK_SLACK_S: i32 = 6;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
         Place,
         Walk { target: [f32; 3], ratio: f32 },
         Stand,
         Turn { heading: f32 },
         Keep,
}

pub fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

 pub fn move_ratio(move_state: u8) -> Option<f32> {
    match move_state {
        MOVE_WALK => Some(1.0),
        MOVE_RUN => Some(2.0),
        MOVE_SPRINT => Some(3.0),
        _ => None,
    }
}

 fn ratio_for_speed(speed: f32) -> f32 {
    if speed < 2.2 {
        1.0
    } else if speed < 5.5 {
        2.0
    } else {
        3.0
    }
}

 pub fn angle_between(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(std::f32::consts::TAU);
    d.min(std::f32::consts::TAU - d)
}

   #[derive(Debug, Default, Clone, Copy)]
pub struct Steer {
    last_task_ms: u64,
    standing: bool,
    last_turn_ms: u64,
    progress: Option<([f32; 3], u64)>,
         behind_since: Option<u64>,
}

impl Steer {
              pub fn step(&mut self, mode: Puppet, sample: &Sample, ghost: Option<([f32; 3], f32)>, on_screen: bool, now: u64) -> Step {
        let (Puppet::Task, Some((at, heading))) = (mode, ghost) else { return Step::Place };
        if sample.latest.move_state == MOVE_VEHICLE {
            return self.place();
        }
        let off = distance(at, sample.pos);
        if off > SNAP_FAR_M || (off > SNAP_HIDDEN_M && !on_screen) {
            return self.place();
        }
        if off > BEHIND_M {
            if now.saturating_sub(*self.behind_since.get_or_insert(now)) >= BEHIND_MS {
                return self.place();
            }
        } else {
            self.behind_since = None;
        }
        let speed = (sample.vel[0].powi(2) + sample.vel[1].powi(2)).sqrt();
        let moving = speed > STILL_BELOW;
        if moving || off > STAND_WITHIN_M {
            self.standing = false;
            match self.progress {
                Some((from, since)) if distance(at, from) < STUCK_MOVED_M => {
                    if now.saturating_sub(since) >= STUCK_MS && off > STUCK_OFF_M {
                        return self.place();
                    }
                }
                _ => self.progress = Some((at, now)),
            }
            if now.saturating_sub(self.last_task_ms) < TASK_EVERY_MS {
                return Step::Keep;
            }
            self.last_task_ms = now;
            let (target, ratio) = if moving {
                let target = std::array::from_fn(|i| sample.pos[i] + sample.vel[i] * LEAD_S);
                let ratio = move_ratio(sample.latest.move_state).unwrap_or_else(|| ratio_for_speed(speed));
                let behind = (0..2).map(|i| (sample.pos[i] - at[i]) * sample.vel[i]).sum::<f32>() > 0.0;
                let ratio = if behind { (ratio + (off - CATCH_UP_FROM_M).max(0.0) * CATCH_UP_GAIN).min(3.0) } else { ratio };
                (target, ratio)
            } else {
                (sample.pos, if off > 3.0 { 2.0 } else { 1.0 })
            };
            return Step::Walk { target, ratio };
        }
        self.progress = None;
        if !self.standing {
            self.standing = true;
            self.last_turn_ms = now;
            return Step::Stand;
        }
        if angle_between(heading, sample.heading) > TURN_BEYOND && now.saturating_sub(self.last_turn_ms) >= TURN_EVERY_MS {
            self.last_turn_ms = now;
            return Step::Turn { heading: sample.heading };
        }
        Step::Keep
    }

    fn place(&mut self) -> Step {
        *self = Steer::default();
        Step::Place
    }
}

     pub fn go_straight_block(target: [f32; 3], ratio: f32) -> [u8; 0x50] {
    let mut block = [0u8; 0x50];
    for (i, v) in target.iter().enumerate() {
        block[i * 4..i * 4 + 4].copy_from_slice(&v.to_le_bytes());
    }
    block[0x10..0x14].copy_from_slice(&ratio.to_le_bytes());
    block[0x14..0x18].copy_from_slice(&(-1i32).to_le_bytes());
    block[0x20..0x24].copy_from_slice(&40000.0f32.to_le_bytes());
    block
}

 #[derive(Debug, Default)]
pub struct PedCtl {
    pub steer: Steer,
    pub errors: Errors,
    pub placed: u32,
    pub walked: u32,
    pub stood: u32,
    pub turned: u32,
}

   #[derive(Debug, Default)]
pub struct CarCtl {
    pub placed: bool,
    pub errors: Errors,
    pub far_since: Option<u64>,
    pub task_ms: u64,
    pub braking: bool,
    pub tasks: u32,
    pub frame_ms: u64,
    pub snaps: u32,
         pub nudging: bool,
    pub nudged: u32,
         pub still_since: Option<u64>,
    pub snaps_settled: u32,
         pub snaps_far: u32,
    pub snaps_stuck: u32,
    pub snap_logged_ms: u64,
         pub frozen: bool,
         pub tilted_ms: u64,
         pub inputs: u32,
}

 #[derive(Debug, Default, Clone, Copy)]
pub struct Errors {
    sum: f64,
    max: f32,
    count: u32,
         second_sum: f64,
    second_max: f32,
    second_count: u32,
}

impl Errors {
    pub fn add(&mut self, metres: f32) {
        if metres.is_finite() {
            self.sum += f64::from(metres);
            self.max = self.max.max(metres);
            self.count += 1;
            self.second_sum += f64::from(metres);
            self.second_max = self.second_max.max(metres);
            self.second_count += 1;
        }
    }

         pub fn take(&mut self) -> (f32, f32, u32) {
        let out = (if self.count == 0 { 0.0 } else { (self.sum / f64::from(self.count)) as f32 }, self.max, self.count);
        (self.sum, self.max, self.count) = (0.0, 0.0, 0);
        out
    }

         pub fn take_second(&mut self) -> (f32, f32, u32) {
        let mean = if self.second_count == 0 { 0.0 } else { (self.second_sum / f64::from(self.second_count)) as f32 };
        let out = (mean, self.second_max, self.second_count);
        (self.second_sum, self.second_max, self.second_count) = (0.0, 0.0, 0);
        out
    }
}

 pub fn clock_ahead(host: &WorldState, own: &WorldState) -> i32 {
    let seconds = |w: &WorldState| i32::from(w.hour) * 3600 + i32::from(w.minute) * 60 + i32::from(w.second);
    (seconds(host) - seconds(own) + 43_200).rem_euclid(86_400) - 43_200
}

 pub fn main_weather(w: &WorldState) -> u32 {
    if w.blend < 0.5 { w.weather_prev } else { w.weather_next }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::{MOVE_STILL, PlayerState};
    use crate::smooth::Mode;

    fn sample(move_state: u8, vel: [f32; 3]) -> Sample {
        Sample {
            pos: [100.0, 200.0, 30.0],
            vel,
            heading: 0.0,
            tilt: [0.0; 2],
            latest: PlayerState { move_state, ..Default::default() },
            mode: Mode::Between,
            age_ms: 0,
        }
    }

    const SCREEN: bool = true;

    #[test]
    fn warp_mode_places_every_frame() {
        let s = sample(MOVE_RUN, [4.0, 0.0, 0.0]);
        assert_eq!(Steer::default().step(Puppet::Warp, &s, Some((s.pos, 0.0)), SCREEN, 0), Step::Place);
        assert_eq!(Steer::default().step(Puppet::Task, &s, None, SCREEN, 0), Step::Place, "nowhere yet");
    }

    #[test]
    fn a_moving_copy_walks_ahead_and_is_re_tasked_every_150_ms() {
        let s = sample(MOVE_RUN, [4.0, 0.0, 0.0]);
        let near = ([99.0, 200.0, 30.0], 0.0);
        let mut steer = Steer::default();
        let Step::Walk { target, ratio } = steer.step(Puppet::Task, &s, Some(near), SCREEN, 1000) else { panic!("walks") };
        assert_eq!(target, [102.0, 200.0, 30.0]);
        assert!((ratio - 2.35).abs() < 1e-4, "{ratio}");
        assert_eq!(Steer::default().step(Puppet::Task, &s, Some((s.pos, 0.0)), SCREEN, 1000), Step::Walk { target: [102.0, 200.0, 30.0], ratio: 2.0 });
        assert!(matches!(Steer::default().step(Puppet::Task, &s, Some(([101.0, 200.0, 30.0], 0.0)), SCREEN, 1000), Step::Walk { ratio: 2.0, .. }));
        assert_eq!(steer.step(Puppet::Task, &s, Some(([99.5, 200.0, 30.0], 0.0)), SCREEN, 1100), Step::Keep, "its destination is fresh");
        assert!(matches!(steer.step(Puppet::Task, &s, Some(([100.0, 200.0, 30.0], 0.0)), SCREEN, 1150), Step::Walk { .. }));
        let s = sample(MOVE_STILL, [6.0, 0.0, 0.0]);
        assert!(matches!(Steer::default().step(Puppet::Task, &s, Some(near), SCREEN, 1000), Step::Walk { ratio: 3.0, .. }));
    }

    #[test]
    fn a_lost_copy_is_placed_but_only_far_or_unseen() {
        let s = sample(MOVE_RUN, [4.0, 0.0, 0.0]);
        let behind = |x: f32| Some(([100.0 - x, 200.0, 30.0], 0.0));
        assert!(matches!(Steer::default().step(Puppet::Task, &s, behind(10.0), SCREEN, 1000), Step::Walk { .. }), "seen: it runs to catch up");
        assert_eq!(Steer::default().step(Puppet::Task, &s, behind(10.0), !SCREEN, 1000), Step::Place);
        assert_eq!(Steer::default().step(Puppet::Task, &s, behind(40.0), SCREEN, 1000), Step::Place);
    }

    #[test]
    fn a_copy_that_never_catches_up_is_placed() {
        let mut steer = Steer::default();
        let s = sample(MOVE_SPRINT, [0.0, 7.0, 0.0]);
        for (i, t) in [1000u64, 2000, 3000].into_iter().enumerate() {
            let at = Some(([100.0, 194.0 + i as f32 * 0.5, 30.0], 0.0));
            assert!(matches!(steer.step(Puppet::Task, &s, at, SCREEN, t), Step::Walk { .. }), "{t}");
        }
        assert_eq!(steer.step(Puppet::Task, &s, Some(([100.0, 195.0, 30.0], 0.0)), SCREEN, 3600), Step::Place);
    }

    #[test]
    fn a_stuck_copy_is_placed() {
        let s = sample(MOVE_WALK, [1.5, 0.0, 0.0]);
        let stuck = Some(([97.0, 200.0, 30.0], 0.0));
        let mut steer = Steer::default();
        assert!(matches!(steer.step(Puppet::Task, &s, stuck, SCREEN, 1000), Step::Walk { .. }));
        assert!(matches!(steer.step(Puppet::Task, &s, stuck, SCREEN, 2000), Step::Walk { .. }));
        assert_eq!(steer.step(Puppet::Task, &s, stuck, SCREEN, 2500), Step::Place);
    }

    #[test]
    fn a_standing_copy_stands_once_and_turns_to_face() {
        let s = sample(MOVE_STILL, [0.0; 3]);
        let mut steer = Steer::default();
        let close = |heading| Some(([100.2, 200.0, 30.0], heading));
        assert_eq!(steer.step(Puppet::Task, &s, close(0.0), SCREEN, 1000), Step::Stand);
        assert_eq!(steer.step(Puppet::Task, &s, close(0.0), SCREEN, 1100), Step::Keep, "left alone: its idle plays");
        assert_eq!(steer.step(Puppet::Task, &s, close(1.0), SCREEN, 1500), Step::Keep, "turned not long ago");
        assert_eq!(steer.step(Puppet::Task, &s, close(1.0), SCREEN, 2000), Step::Turn { heading: 0.0 });
        assert_eq!(steer.step(Puppet::Task, &s, close(6.2), SCREEN, 4000), Step::Keep, "6.2 rad is 5 degrees from 0");
        assert_eq!(
            Steer::default().step(Puppet::Task, &s, Some(([98.0, 200.0, 30.0], 0.0)), SCREEN, 1000),
            Step::Walk { target: s.pos, ratio: 1.0 }
        );
        let driving = sample(MOVE_VEHICLE, [20.0, 0.0, 0.0]);
        assert_eq!(Steer::default().step(Puppet::Task, &driving, close(0.0), SCREEN, 1000), Step::Place);
    }

    #[test]
    fn a_car_is_pulled_toward_its_place_not_placed() {
        let v = car_velocity([10.0, 0.0, 5.0], [20.0, 0.0, 0.0], [9.0, 0.5, 5.2], [19.0, 0.0, -0.4]);
        assert!((v[0] - 24.0).abs() < 1e-4 && (v[1] + 2.0).abs() < 1e-4, "{v:?}");
        assert_eq!(v[2], -0.4, "height left to its suspension");
        let v = car_velocity([20.0, 0.0, 0.0], [0.0; 3], [0.0; 3], [0.0; 3]);
        assert!((v[0] - 15.0).abs() < 1e-4);
        assert!(!car_snaps(5.0, 0.0) && car_snaps(6.5, 0.0) && !car_snaps(10.0, 40.0) && car_snaps(13.0, 40.0));
    }

    #[test]
    fn the_driving_task_is_aimed_ahead() {
        let lead = car_lead([0.0, 0.0, 0.0], [10.0, 0.0, 0.0], 0.0);
        assert!((lead[0] - 10.0).abs() < 1e-4 && lead[1].abs() < 1e-4);
        let lead = car_lead([0.0, 0.0, 0.0], [2.0, 0.0, 0.0], 0.0);
        assert!((lead[0] - 4.0).abs() < 1e-4, "at least 4 m ahead");
        let lead = car_lead([0.0, 0.0, 0.0], [0.0; 3], 0.0);
        assert!((lead[1] - 4.0).abs() < 1e-4, "stopped: along its heading, +y");
    }

    #[test]
    fn a_car_turns_the_short_way() {
        let yaw = car_yaw(6.2, 0.1, 1.0);
        assert!((yaw - 6.383).abs() < 0.01, "{yaw}");
        assert_eq!(car_yaw(1.0, 2.0, 0.0), 1.0);
    }

    #[test]
    fn the_go_straight_block_has_the_layout_the_native_reads() {
        let block = go_straight_block([1.0, 2.0, 3.0], 2.0);
        assert_eq!(block[0..4], 1.0f32.to_le_bytes());
        assert_eq!(block[8..12], 3.0f32.to_le_bytes());
        assert_eq!(block[12..16], [0; 4]);
        assert_eq!(block[0x10..0x14], 2.0f32.to_le_bytes());
        assert_eq!(block[0x14..0x18], [0xFF; 4]);
        assert_eq!(block[0x18..0x20], [0; 8]);
        assert_eq!(block[0x20..0x24], [0x00, 0x40, 0x1C, 0x47]);
        assert!(block[0x24..].iter().all(|&b| b == 0));
    }

    #[test]
    fn errors_average_and_start_over() {
        let mut e = Errors::default();
        for m in [0.5, 1.5, f32::NAN] {
            e.add(m);
        }
        assert_eq!(e.take(), (1.0, 1.5, 2));
        assert_eq!(e.take(), (0.0, 0.0, 0));
    }

    #[test]
    fn clocks_compare_across_midnight() {
        let at = |hour, minute, second| WorldState { hour, minute, second, ..Default::default() };
        assert_eq!(clock_ahead(&at(12, 0, 30), &at(12, 0, 0)), 30);
        assert_eq!(clock_ahead(&at(0, 1, 0), &at(23, 59, 0)), 120);
        assert_eq!(clock_ahead(&at(23, 59, 0), &at(0, 1, 0)), -120);
        assert_eq!(clock_ahead(&at(18, 0, 0), &at(6, 0, 0)), -43_200);
    }

    #[test]
    fn the_main_weather_is_the_larger_share() {
        let w = WorldState { weather_prev: 1, weather_next: 2, blend: 0.4, ..Default::default() };
        assert_eq!(main_weather(&w), 1);
        assert_eq!(main_weather(&WorldState { blend: 0.6, ..w }), 2);
    }
}

#[cfg(test)]
mod car_command_tests {
    use super::*;

    #[test]
    fn a_stopped_car_close_by_is_left_and_further_glides() {
        let (v, n) = car_command([0.9, 0.0, 0.0], [0.0; 3], [0.0; 3], [0.0; 3], true);
        assert_eq!((v, n), (None, false));
        let (v, _) = car_command([5.0, 0.0, 0.0], [0.0; 3], [0.0; 3], [0.0; 3], false);
        assert_eq!(v, Some([2.0, 0.0, 0.0]));
        let (v, _) = car_command([2.9, 0.0, 0.0], [0.0; 3], [0.0; 3], [0.0; 3], false);
        assert_eq!(v, None);
        let (v, _) = car_command([4.0, 0.0, 0.0], [0.0; 3], [0.0; 3], [0.0; 3], false);
        assert_eq!(v, Some([2.0, 0.0, 0.0]));
    }

    #[test]
    fn a_copy_rolling_on_when_the_car_stopped_is_braked_to_the_stop() {
        let (v, _) = car_command([3.0, 0.0, 0.0], [0.0; 3], [0.0; 3], [12.0, 0.0, 0.0], false);
        let v = v.unwrap();
        assert!((v[0] - 6.0).abs() < 1e-4 && v[1].abs() < 1e-4, "{v:?}");
        let (v, _) = car_command([30.0, 0.0, 0.0], [0.0; 3], [0.0; 3], [2.0, 0.0, 0.0], false);
        assert!((v.unwrap()[0] - 2.0).abs() < 1e-4);
        let (v, _) = car_command([-3.0, 0.0, 0.0], [0.0; 3], [0.0; 3], [8.0, 0.0, 0.0], false);
        assert!((v.unwrap()[0] - 4.0).abs() < 1e-4);
    }

    #[test]
    fn a_moving_car_is_nudged_with_a_margin_and_never_backwards() {
        assert_eq!(car_command([1.0, 0.0, 0.0], [10.0, 0.0, 0.0], [0.0; 3], [10.0, 0.0, 0.0], false).1, false);
        assert!(car_command([2.0, 0.0, 0.0], [10.0, 0.0, 0.0], [0.0; 3], [10.0, 0.0, 0.0], false).1);
        assert!(car_command([1.0, 0.0, 0.0], [10.0, 0.0, 0.0], [0.0; 3], [10.0, 0.0, 0.0], true).1);
        let (v, _) = car_command([0.0; 3], [2.0, 0.0, 0.0], [5.0, 0.0, 0.0], [2.0, 0.0, 0.0], false);
        assert!(v.unwrap()[0].abs() < 1e-4, "{v:?}");
    }

    #[test]
    fn car_inputs_are_bent_toward_the_players_car() {
        let gas = CarInput { throttle: 0.5, ..CarInput::default() };
        assert_eq!(car_input_toward(gas, [0.0, 0.0, 0.0], 0.0, [0.0, 0.0, 0.0], 0.0), gas);
        let behind = car_input_toward(gas, [0.0, 2.0, 0.0], 0.0, [0.0, 0.0, 0.0], 0.0);
        assert!((behind.throttle - 0.8).abs() < 1e-5, "{behind:?}");
        let ahead = car_input_toward(gas, [0.0, -3.0, 0.0], 0.0, [0.0, 0.0, 0.0], 0.0);
        assert!(ahead.throttle < 0.5, "{ahead:?}");
        let left = car_input_toward(gas, [-2.0, 0.0, 0.0], 0.0, [0.0, 0.0, 0.0], 0.0);
        assert!((left.steer - 0.3).abs() < 1e-5, "{left:?}");
        let turned = car_input_toward(gas, [0.0, 0.0, 0.0], 1.0, [0.0, 0.0, 0.0], 0.0);
        assert!((turned.steer - 0.5).abs() < 1e-5, "{turned:?}");
        let brake = CarInput { brake: 1.0, ..CarInput::default() };
        assert_eq!(car_input_toward(brake, [0.0, 5.0, 0.0], 0.0, [0.0, 0.0, 0.0], 0.0).throttle, 0.0);
    }

}
