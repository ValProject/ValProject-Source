                use super::*;
use crate::control::{self, Command, Live, Phase, Set};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

 pub(super) static RELOAD_ASKED: AtomicBool = AtomicBool::new(false);
 pub(super) static RELOAD_FROM: std::sync::Mutex<(String, String)> = std::sync::Mutex::new((String::new(), String::new()));

  fn reload_now(resume: String) {
    tracing::info!(resume, "coop: world tidied: reloading");
    crate::entry::begin_reload(resume);
    let (path, by) = std::mem::take(&mut *RELOAD_FROM.lock().unwrap_or_else(|e| e.into_inner()));
    if !crate::host::reload(&path, &by) {
        tracing::error!("coop: the program cannot reload co-op");
    }
}

 static BUILD: AtomicU64 = AtomicU64::new(0);

 struct Run {
         active: bool,
         stopping: Option<u32>,
    then: Option<Command>,
    was_connected: bool,
    phase: Phase,
    since: Instant,
    published: Instant,
         bytes: (u64, u64),
         reload: Option<String>,
}

static RUN: Mutex<Option<Run>> = Mutex::new(None);

 const PUBLISH_MS: u128 = 500;

 pub(super) fn open_net(config: &Config, build: u64) -> Result<Net, String> {
    BUILD.store(build, Ordering::Relaxed);
    if crate::standby() {
        return Ok(Net::idle(Instant::now()));
    }
    Net::start(NetConfig { role: config.role, bind: config.bind, host: config.host, hello: Hello::new(build, &config.name), reckon: config.reckon })
        .map_err(|e| format!("UDP socket on {}: {e}", config.bind))
}

 fn bind_for(role: Role, host: Option<SocketAddr>, port: u16) -> SocketAddr {
    match (role, host) {
        (Role::Host, _) => SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), port),
        (Role::Guest, Some(h)) if h.ip().is_loopback() => SocketAddr::new(h.ip(), 0),
        (Role::Guest, Some(SocketAddr::V6(_))) => SocketAddr::new(IpAddr::V6(Ipv6Addr::UNSPECIFIED), 0),
        (Role::Guest, _) => SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0),
    }
}

impl Game {
                             pub(super) unsafe fn control_step(&mut self) -> bool {
        let mut run = RUN.lock().unwrap_or_else(|e| e.into_inner()).take().unwrap_or_else(|| Run {
            active: self.net.running(),
            stopping: None,
            then: None,
            was_connected: false,
            phase: Phase::Standby,
            since: Instant::now(),
            published: Instant::now(),
            bytes: (0, 0),
            reload: None,
        });
        unsafe {
            for cmd in control::take() {
                self.apply(&mut run, cmd);
            }
            if RELOAD_ASKED.swap(false, Ordering::AcqRel) && run.reload.is_none() {
                let resume = if run.active { self.resume_line() } else { String::new() };
                tracing::info!(resume, "coop: reload asked: tidying the world first");
                run.then = None;
                if run.active {
                    self.stop_begin(&mut run);
                    run.reload = Some(resume);
                } else if run.stopping.is_some() {
                    run.reload = Some(resume);
                } else {
                    self.release_cam();
                    self.blips_clear();
                    reload_now(resume);
                }
            }
            if let Some(frames) = run.stopping {
                self.stop_step(&mut run, frames);
            }
            if !run.active && self.debug.is_some() {
                self.debug_step();  
            }
        }
        self.publish_live(&mut run);
        let go = run.active && run.stopping.is_none();
        *RUN.lock().unwrap_or_else(|e| e.into_inner()) = Some(run);
        go
    }

    unsafe fn apply(&mut self, run: &mut Run, cmd: Command) {
        tracing::info!(?cmd, "coop: menu");
        unsafe {
            match cmd {
                Command::Off => {
                    run.then = None;
                    if run.active {
                        self.stop_begin(run);
                    }
                }
                Command::Host { .. } | Command::Join { .. } | Command::Retry => {
                    if run.active {
                        run.then = Some(cmd);
                        self.stop_begin(run);
                    } else if run.stopping.is_some() {
                        run.then = Some(cmd);
                    } else {
                        self.start(run, cmd);
                    }
                }
                Command::Set(set) => self.set(set),
                Command::Forget => {}
                Command::Meet => self.meet = true,
                Command::Open => {}
            }
        }
    }

    unsafe fn set(&mut self, set: Set) {
        match set {
            Set::Crowd(on) => self.config.crowd = on,
            Set::Time(on) => self.config.time = on,
            Set::Weather(w) => self.config.weather = w,
            Set::Puppet(p) => self.config.puppet = p,
            Set::Ghost(on) => {
                self.config.ghost = on;
                if on {
                    if matches!(self.ghost, Ghost::Off) {
                        self.ghost = Ghost::Absent { retry_ms: 0 };
                    }
                } else {
                    unsafe {
                        self.unseat();
                        self.ghost_remove(Ghost::Off);
                    }
                }
            }
            _ => {}
        }
    }

         unsafe fn ghost_remove(&mut self, next: Ghost) {
        match std::mem::replace(&mut self.ghost, next) {
            Ghost::Live { entity, .. } => unsafe { self.delete(entity) },
            Ghost::Pending { holder, .. } => self.crowd_orphans.push((holder, false)),
            _ => {}
        }
    }

    unsafe fn start(&mut self, run: &mut Run, cmd: Command) {
        let settings = control::settings();
        let (role, host, port) = match cmd {
            Command::Host { port } => (Role::Host, None, port.unwrap_or(settings.port)),
            Command::Join { addr, .. } => (Role::Guest, Some(addr), 0),
            _ => return,  
        };
        let bind = bind_for(role, host, port);
        self.config.name = crate::config::shown_name(role, &settings.name);
        let hello = Hello::new(BUILD.load(Ordering::Relaxed), &self.config.name);
        match Net::start_at(NetConfig { role, bind, host, hello, reckon: self.config.reckon }, self.net.started()) {
            Ok(net) => {
                tracing::info!(?role, ?host, local = %net.local_addr(), "coop: started from the menu");
                self.net = net;
                (self.config.role, self.config.host, self.config.bind) = (role, host, bind);
                self.peer_name.clear();
                if self.config.ghost && matches!(self.ghost, Ghost::Off) {
                    self.ghost = Ghost::Absent { retry_ms: 0 };
                }
                run.active = true;
                run.was_connected = false;
            }
            Err(e) => control::fail(format!("could not open UDP {bind}: {e}")),
        }
    }

         unsafe fn stop_begin(&mut self, run: &mut Run) {
        tracing::info!("coop: turning off from the menu");
        self.net = Net::idle(self.net.started());
        run.active = false;
        run.stopping = Some(0);
        unsafe {
            self.unseat();
            let next = if self.config.ghost { Ghost::Absent { retry_ms: 0 } } else { Ghost::Off };
            self.ghost_remove(next);
            self.blips_clear();
            match std::mem::replace(&mut self.car, Car::Absent { retry_ms: 0 }) {
                Car::Live { entity, .. } => self.delete_vehicle(entity),
                Car::Pending { holder, .. } => self.crowd_orphans.push((holder, true)),
                Car::Absent { .. } => {}
            }
            self.seated = None;
            self.car_park = None;
            self.car_look = None;
            self.car_look_applied = None;
            self.outfit_worn = None;
            let ids: Vec<u16> = self.copies.keys().copied().collect();
            let copies = ids.len();
            for id in ids {
                self.crowd_remove(id);
            }
            for rest in self.pool.drain() {
                self.rest_delete(rest);
            }
            for (entity, _) in std::mem::take(&mut self.extras) {
                self.delete(entity);
            }
            for (holder, ..) in std::mem::take(&mut self.extra_pending) {
                self.crowd_orphans.push((holder, false));
            }
            if self.crowd_quiet || self.quiet {
                self.crowd_back();
            }
            if self.weather_set.take().is_some() {
                self.call(Native::CLEAR_WEATHER_TYPE_PERSIST, Args::new());
            }
            tracing::info!(copies, pending = self.crowd_orphans.len(), "coop: copies removed, the crowd given back");
        }
        self.crowd_quiet = false;
        self.quiet = false;
        self.crowd_sharing = false;
        self.heards.clear();
        self.crowd_ids.clear();
        self.crowd_kept.clear();
        self.crowd_looks.clear();
        self.crowd_outfits.clear();
        self.crowd_unheard.clear();
        self.crowd_look_sent.clear();
        self.crowd_outfit_sent.clear();
        self.peer_name.clear();
        self.epoch = 0;
        self.world_seen = 0;
        self.host_clock.clear();
        self.own_look_sent = (0, 0);
        crate::ui::set_status(None);
        crate::ui::set_tag(None);
    }

         unsafe fn stop_step(&mut self, run: &mut Run, frames: u32) {
        unsafe {
            self.crowd_orphans_step();
            if let Some(dress) = self.dress.take()
                && let DressPoll::Going(dress) = self.dress_poll(dress, false)
            {
                self.dress = Some(dress);
            }
            if let Some((id, dress)) = self.crowd_dress.take()
                && let DressPoll::Going(dress) = self.dress_poll(dress, false)
            {
                self.crowd_dress = Some((id, dress));
            }
        }
        let left = self.left();
        if left > 0 && frames < SPAWN_FRAMES {
            run.stopping = Some(frames + 1);
            return;
        }
        if left > 0 {
            for (holder, _) in std::mem::take(&mut self.crowd_orphans) {
                std::mem::forget(holder);
            }
            tracing::warn!(left, "coop: creations still running when co-op went off: left held");
        }
        run.stopping = None;
        tracing::info!(frames, "coop: off; standby");
        if let Some(resume) = run.reload.take() {
            unsafe { self.release_cam() };
            reload_now(resume);
            return;
        }
        if let Some(cmd) = run.then.take() {
            unsafe { self.start(run, cmd) };
        }
    }

         fn resume_line(&self) -> String {
        match (self.config.role, self.config.host) {
            (Role::Guest, Some(host)) => format!("join {host}"),
            (Role::Guest, None) => String::new(),
            (Role::Host, _) => format!("host {}", self.net.local_addr().port()),
        }
    }

         fn left(&self) -> u32 {
        (self.crowd_orphans.len() + usize::from(self.dress.is_some()) + usize::from(self.crowd_dress.is_some())) as u32
    }

    fn publish_live(&mut self, run: &mut Run) {
        let (connected, rtt_ms, stats, peer) = {
            let shared = self.net.shared();
            (shared.connected, shared.rtt_ms, shared.stats, shared.peer_name.clone())
        };
        run.was_connected |= connected;
        let role = run.active.then_some(self.config.role);
        let phase = control::phase(role, run.stopping.is_some(), connected, run.was_connected);
        if phase != run.phase {
            run.phase = phase;
            run.since = Instant::now();
        } else if run.published.elapsed().as_millis() < PUBLISH_MS {
            return;
        }
        let seconds = run.published.elapsed().as_secs_f32().max(0.001);
        let kbps = |now: u64, was: u64| now.saturating_sub(was) as f32 * 8.0 / 1000.0 / seconds;
        let (kbps_out, kbps_in) = (kbps(stats.bytes_sent, run.bytes.0), kbps(stats.bytes_received, run.bytes.1));
        run.bytes = (stats.bytes_sent, stats.bytes_received);
        run.published = Instant::now();
        control::publish(Live {
            phase,
            role,
            local: self.net.running().then(|| self.net.local_addr()),
            host: if self.config.role == Role::Guest { self.config.host } else { None },
            peer,
            for_s: run.since.elapsed().as_secs(),
            rtt_ms: rtt_ms.filter(|_| connected),
            kbps_in,
            kbps_out,
            sent: stats.sent,
            received: stats.received,
            lost: stats.lost,
            late: stats.late,
            resent: stats.reliable_resent,
            waiting: stats.reliable_waiting,
            by_type: stats.by_type(),
            left: self.left() + self.copies.len() as u32 + self.pool.len() as u32,
            copies: self.copies.len() as u32,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_role_binds_where_config_would() {
        assert_eq!(bind_for(Role::Host, None, 7800), "0.0.0.0:7800".parse().unwrap());
        assert_eq!(bind_for(Role::Guest, Some("127.0.0.1:7790".parse().unwrap()), 0), "127.0.0.1:0".parse().unwrap());
        assert_eq!(bind_for(Role::Guest, Some("[2001:db8::1]:7790".parse().unwrap()), 0), "[::]:0".parse().unwrap());
        assert_eq!(bind_for(Role::Guest, Some("203.0.113.9:7790".parse().unwrap()), 0), "0.0.0.0:0".parse().unwrap());
    }
}
