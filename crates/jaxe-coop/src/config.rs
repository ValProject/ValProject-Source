                         use std::net::{IpAddr, Ipv4Addr, SocketAddr, ToSocketAddrs};

use crate::session::Role;

pub const DEFAULT_PORT: u16 = 7790;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Puppet {
    Warp,
    Task,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weather {
    Off,
         Type,
         State,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub role: Role,
         pub host: Option<SocketAddr>,
    pub bind: SocketAddr,
    pub name: String,
    pub ghost: bool,
    pub puppet: Puppet,
    pub time: bool,
    pub pool: bool,
         pub reckon: bool,
         pub blips: bool,
              pub follow: bool,
                   pub own: bool,
    pub adopt: bool,
    pub weather: Weather,
         pub crowd: bool,
              pub speech: bool,
}

pub fn switch(value: &str) -> bool {
    matches!(value.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true" | "yes")
}

fn switch_or(value: Option<&str>, default: bool) -> bool {
    match value.map(str::trim) {
        None | Some("") => default,
        Some(v) => switch(v),
    }
}

 pub(crate) fn peer(text: &str, default_port: u16) -> Result<SocketAddr, String> {
    let text = text.trim();
    if let Ok(addr) = text.parse::<SocketAddr>() {
        return Ok(addr);
    }
    if let Ok(ip) = text.parse::<IpAddr>() {
        return Ok(SocketAddr::new(ip, default_port));
    }
    let with_port = if text.contains(':') { text.to_owned() } else { format!("{text}:{default_port}") };
    with_port
        .to_socket_addrs()
        .ok()
        .and_then(|mut found| found.next())
        .ok_or_else(|| format!("JAXE_COOP_PEER: {text:?} is not an address"))
}

impl Config {
              pub fn from(get: &dyn Fn(&str) -> Option<String>) -> Result<Self, String> {
        let text = |name: &str| get(name).map(|v| v.trim().to_owned()).filter(|v| !v.is_empty());
        let port = match text("JAXE_COOP_PORT") {
            Some(v) => v.parse::<u16>().ok().filter(|&p| p != 0).ok_or(format!("JAXE_COOP_PORT: {v:?} is not a port"))?,
            None => DEFAULT_PORT,
        };
        let role = match text("JAXE_COOP_ROLE").map(|v| v.to_ascii_lowercase()).as_deref() {
            None | Some("host") => Role::Host,
            Some("guest") => Role::Guest,
            Some(other) => return Err(format!("JAXE_COOP_ROLE: {other:?} is neither host nor guest")),
        };
        let host = match (role, text("JAXE_COOP_PEER")) {
            (Role::Guest, Some(v)) => Some(peer(&v, port)?),
            (Role::Guest, None) => return Err("JAXE_COOP_PEER: a guest needs the host's address".into()),
            (Role::Host, _) => None,
        };
        let bind_ip = match text("JAXE_COOP_BIND") {
            Some(v) => v.parse::<IpAddr>().map_err(|_| format!("JAXE_COOP_BIND: {v:?} is not an address"))?,
            None => match host {
                Some(h) if h.ip().is_loopback() => h.ip(),
                Some(SocketAddr::V6(_)) => IpAddr::V6(std::net::Ipv6Addr::UNSPECIFIED),
                _ => IpAddr::V4(Ipv4Addr::UNSPECIFIED),
            },
        };
        let bind = SocketAddr::new(bind_ip, if role == Role::Host { port } else { 0 });
        let puppet = match text("JAXE_COOP_PUPPET").map(|v| v.to_ascii_lowercase()).as_deref() {
            None | Some("task") => Puppet::Task,
            Some("warp") => Puppet::Warp,
            Some(other) => return Err(format!("JAXE_COOP_PUPPET: {other:?} is neither warp nor task")),
        };
        let weather = match text("JAXE_COOP_WEATHER").map(|v| v.to_ascii_lowercase()).as_deref() {
            Some("type") => Weather::Type,
            None | Some("state" | "on") => Weather::State,
            Some("off") => Weather::Off,
            Some(other) => return Err(format!("JAXE_COOP_WEATHER: {other:?} is not type, state or off")),
        };
        Ok(Self {
            role,
            host,
            bind,
            name: shown_name(role, text("JAXE_COOP_NAME").as_deref().unwrap_or("")),
            ghost: switch_or(text("JAXE_COOP_GHOST").as_deref(), true),
            puppet,
            time: switch_or(text("JAXE_COOP_TIME").as_deref(), true),
            pool: switch_or(text("JAXE_COOP_POOL").as_deref(), false),
            reckon: switch_or(text("JAXE_COOP_RECKON").as_deref(), true),
            blips: switch_or(text("JAXE_COOP_BLIPS").as_deref(), true),
            follow: switch_or(text("JAXE_COOP_FOLLOW").as_deref(), true),
            own: switch_or(text("JAXE_COOP_OWN").as_deref(), false),
            adopt: switch_or(text("JAXE_COOP_ADOPT").as_deref(), false),
            weather,
            crowd: switch_or(text("JAXE_COOP_CROWD").as_deref(), true),
            speech: switch_or(text("JAXE_COOP_SPEECH").as_deref(), false),
        })
    }

    pub fn from_env() -> Result<Self, String> {
        Self::from(&|name| std::env::var(name).ok())
    }
}

   pub fn shown_name(role: Role, name: &str) -> String {
    let name = name.trim();
    if name.is_empty() || name.eq_ignore_ascii_case("player") {
        match role {
            Role::Host => "Player 1".into(),
            Role::Guest => "Player 2".into(),
        }
    } else {
        name.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(vars: &[(&str, &str)]) -> Result<Config, String> {
        let vars: Vec<(String, String)> = vars.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect();
        Config::from(&|name| vars.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone()))
    }

    #[test]
    fn nothing_set_is_a_host_on_the_default_port() {
        let c = config(&[]).unwrap();
        assert_eq!(c.role, Role::Host);
        assert_eq!(c.bind, "0.0.0.0:7790".parse().unwrap());
        assert_eq!((c.host, c.ghost, c.puppet, c.time, c.weather), (None, true, Puppet::Task, true, Weather::State));
        assert_eq!(c.name, "Player 1");
    }

    #[test]
    fn players_are_anonymous_by_role_unless_named() {
        assert_eq!(shown_name(Role::Guest, ""), "Player 2");
        assert_eq!(shown_name(Role::Host, " player "), "Player 1");
        assert_eq!(shown_name(Role::Guest, "Sam"), "Sam");
    }

    #[test]
    fn a_guest_needs_the_hosts_address() {
        assert!(config(&[("JAXE_COOP_ROLE", "guest")]).unwrap_err().contains("JAXE_COOP_PEER"));
        let c = config(&[("JAXE_COOP_ROLE", "Guest"), ("JAXE_COOP_PEER", "203.0.113.9")]).unwrap();
        assert_eq!(c.host, Some("203.0.113.9:7790".parse().unwrap()));
        assert_eq!(c.bind, "0.0.0.0:0".parse().unwrap());
        let c = config(&[("JAXE_COOP_ROLE", "guest"), ("JAXE_COOP_PEER", "203.0.113.9:9000"), ("JAXE_COOP_PORT", "8000")]).unwrap();
        assert_eq!(c.host, Some("203.0.113.9:9000".parse().unwrap()));
        let c = config(&[("JAXE_COOP_ROLE", "guest"), ("JAXE_COOP_PEER", "[2001:db8::1]:9000")]).unwrap();
        assert_eq!(c.bind, "[::]:0".parse().unwrap());
    }

    #[test]
    fn a_guest_of_a_loopback_host_binds_loopback() {
        let c = config(&[("JAXE_COOP_ROLE", "guest"), ("JAXE_COOP_PEER", "127.0.0.1"), ("JAXE_COOP_PORT", "7791")]).unwrap();
        assert_eq!(c.host, Some("127.0.0.1:7791".parse().unwrap()));
        assert_eq!(c.bind, "127.0.0.1:0".parse().unwrap());
    }

    #[test]
    fn the_rest_is_read_and_checked() {
        let c = config(&[
            ("JAXE_COOP_BIND", "127.0.0.1"),
            ("JAXE_COOP_PORT", "7800"),
            ("JAXE_COOP_NAME", " Ann "),
            ("JAXE_COOP_GHOST", "off"),
            ("JAXE_COOP_PUPPET", "warp"),
            ("JAXE_COOP_TIME", "0"),
            ("JAXE_COOP_WEATHER", "state"),
        ])
        .unwrap();
        assert_eq!(c.bind, "127.0.0.1:7800".parse().unwrap());
        assert_eq!((c.name.as_str(), c.ghost, c.puppet, c.time, c.weather), ("Ann", false, Puppet::Warp, false, Weather::State));
        for (name, value) in [
            ("JAXE_COOP_ROLE", "server"),
            ("JAXE_COOP_PORT", "0"),
            ("JAXE_COOP_PORT", "70000"),
            ("JAXE_COOP_BIND", "here"),
            ("JAXE_COOP_PUPPET", "fly"),
            ("JAXE_COOP_WEATHER", "sunny"),
        ] {
            assert!(config(&[(name, value)]).unwrap_err().starts_with(name), "{name}={value}");
        }
        assert!(switch("ON") && switch("1") && !switch("") && !switch("off"));
    }
}
