//! Does the phone reach this computer? (0083) While the discovery waits,
//! two things are watched: who asks the local network for Spotify devices
//! (mDNS, read passively), and who opens a connection to the discovery's
//! port (this process's own sockets, in `/proc/net/tcp*`). A phone that
//! asks and never connects found forkstify and was turned away: a
//! firewall, most often. librespot keeps its server and its mDNS
//! responder to itself, so neither is asked; the watch stands beside them.
//!
//! Linux only: elsewhere the watch says nothing, and the interfaces keep
//! their plain help.
use std::net::IpAddr;

/// What the watch has found so far — each one told once, as it changes.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Reach {
    /// A device of the network (`from`, its address) asks for Spotify
    /// devices: the phone is looking.
    Seen { from: String },
    /// It asked a while ago and never connected: something on this
    /// computer turns it away. `command` opens the port with the firewall
    /// found, when one is.
    Blocked { from: String, firewall: Firewall, command: Option<String> },
    /// A device connected to the discovery: the phone sees forkstify, it
    /// is only left to pick it.
    Reached { from: String },
}

/// The firewall this computer runs, as far as can be told without root.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Firewall {
    Ufw,
    Firewalld,
    /// None found that we know: maybe another, maybe the network.
    Unknown,
}

/// How long a device that asked has to connect before it is told turned
/// away. The phone asks for the device's details right after it finds it.
const PATIENCE: std::time::Duration = std::time::Duration::from_secs(6);

const SERVICE: &str = "_spotify-connect._tcp.local";

impl Firewall {
    /// ufw's own configuration is readable by anyone; firewalld is asked
    /// to systemd.
    pub fn detect() -> Firewall {
        let ufw = std::fs::read_to_string("/etc/ufw/ufw.conf")
            .map(|text| text.lines().any(|line| line.trim().eq_ignore_ascii_case("ENABLED=yes")))
            .unwrap_or(false);
        if ufw {
            return Firewall::Ufw;
        }
        let firewalld = std::process::Command::new("systemctl")
            .args(["is-active", "--quiet", "firewalld"])
            .status()
            .map(|status| status.success())
            .unwrap_or(false);
        if firewalld { Firewall::Firewalld } else { Firewall::Unknown }
    }

    /// The command that lets the local network in on `port`, to be run by
    /// the listener: forkstify never changes a firewall itself.
    pub fn command(self, port: u16, lan: Option<IpAddr>) -> Option<String> {
        match self {
            Firewall::Ufw => Some(format!(
                "sudo ufw allow from {} to any port {port} proto tcp comment 'forkstify'",
                private_network(lan)
            )),
            Firewall::Firewalld => Some(format!("sudo firewall-cmd --permanent --add-port={port}/tcp && sudo firewall-cmd --reload")),
            Firewall::Unknown => None,
        }
    }
}

/// The private block this computer's address belongs to — what "the local
/// network" means in a rule, with no netmask to read.
fn private_network(lan: Option<IpAddr>) -> &'static str {
    match lan {
        Some(IpAddr::V4(ip)) if ip.octets()[0] == 10 => "10.0.0.0/8",
        Some(IpAddr::V4(ip)) if ip.octets()[0] == 172 && (16..32).contains(&ip.octets()[1]) => "172.16.0.0/12",
        _ => "192.168.0.0/16",
    }
}

/// Does this mDNS packet ask for Spotify devices? A query (not an
/// answer) with the service among its questions.
fn asks_for_spotify(packet: &[u8]) -> bool {
    if packet.len() < 12 || packet[2] & 0x80 != 0 {
        return false;
    }
    let questions = u16::from_be_bytes([packet[4], packet[5]]);
    let mut at = 12;
    for _ in 0..questions {
        let Some((name, next)) = read_name(packet, at) else { return false };
        if name.eq_ignore_ascii_case(SERVICE) {
            return true;
        }
        at = next + 4; // type and class
    }
    false
}

/// A DNS name at `at`, and where what follows it starts; compression
/// pointers followed, a few at most.
fn read_name(packet: &[u8], mut at: usize) -> Option<(String, usize)> {
    let mut labels: Vec<String> = Vec::new();
    let mut after = None;
    let mut jumps = 0;
    loop {
        let len = *packet.get(at)? as usize;
        if len == 0 {
            return Some((labels.join("."), after.unwrap_or(at + 1)));
        }
        if len & 0xC0 == 0xC0 {
            let pointer = ((len & 0x3F) << 8) | *packet.get(at + 1)? as usize;
            after.get_or_insert(at + 2);
            jumps += 1;
            if jumps > 8 {
                return None;
            }
            at = pointer;
            continue;
        }
        let label = packet.get(at + 1..at + 1 + len)?;
        labels.push(String::from_utf8_lossy(label).into_owned());
        at += 1 + len;
    }
}

/// The remote addresses of the connections to `port` in one of
/// `/proc/net/tcp` or `tcp6`, listening sockets left out. A connection a
/// firewall drops never gets there; one that passed shows, if only
/// briefly.
fn peers_in(table: &str, port: u16) -> Vec<IpAddr> {
    table
        .lines()
        .skip(1)
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            let (local, remote, state) = (fields.get(1)?, fields.get(2)?, fields.get(3)?);
            let local_port = u16::from_str_radix(local.rsplit(':').next()?, 16).ok()?;
            if local_port != port || *state == "0A" {
                return None;
            }
            proc_address(remote.split(':').next()?)
        })
        .collect()
}

/// An address as the kernel prints it: 32-bit words in the machine's
/// order, a mapped IPv4 address made plain.
fn proc_address(hex: &str) -> Option<IpAddr> {
    let words: Option<Vec<u32>> = (0..hex.len() / 8).map(|i| u32::from_str_radix(hex.get(i * 8..i * 8 + 8)?, 16).ok()).collect();
    let bytes: Vec<u8> = words?.into_iter().flat_map(u32::to_ne_bytes).collect();
    match bytes.len() {
        4 => Some(IpAddr::from(<[u8; 4]>::try_from(bytes).ok()?)),
        16 => {
            let ip = std::net::Ipv6Addr::from(<[u8; 16]>::try_from(bytes).ok()?);
            Some(ip.to_ipv4_mapped().map(IpAddr::V4).unwrap_or(IpAddr::V6(ip)))
        }
        _ => None,
    }
}

/// Who is connected to `port` now; `None` when the tables cannot be read.
fn peers(port: u16) -> Option<Vec<IpAddr>> {
    let mut found = Vec::new();
    let mut read = false;
    for table in ["/proc/net/tcp", "/proc/net/tcp6"] {
        if let Ok(text) = std::fs::read_to_string(table) {
            read = true;
            found.extend(peers_in(&text, port));
        }
    }
    read.then_some(found)
}

/// A socket on the mDNS group, beside librespot's responder and the
/// system's: bound to the group's address, so it only ever gets what is
/// sent to everyone and takes no answer meant for another.
fn listen_mdns(lan: Option<IpAddr>) -> std::io::Result<tokio::net::UdpSocket> {
    use socket2::{Domain, Protocol, Socket, Type};
    let group = std::net::Ipv4Addr::new(224, 0, 0, 251);
    let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
    socket.set_reuse_address(true)?;
    #[cfg(unix)]
    socket.set_reuse_port(true)?;
    socket.bind(&std::net::SocketAddr::from((group, 5353)).into())?;
    let interface = match lan {
        Some(IpAddr::V4(ip)) => ip,
        _ => std::net::Ipv4Addr::UNSPECIFIED,
    };
    socket.join_multicast_v4(&group, &interface)?;
    socket.set_nonblocking(true)?;
    tokio::net::UdpSocket::from_std(socket.into())
}

/// The watch's reasoning, apart from the network so it can be tested.
struct Watch {
    lan: Option<IpAddr>,
    asked: std::collections::HashMap<IpAddr, std::time::Instant>,
    reached: bool,
    told: Option<Reach>,
}

impl Watch {
    fn new(lan: Option<IpAddr>) -> Watch {
        Watch { lan, asked: Default::default(), reached: false, told: None }
    }

    /// This computer's own clients are not the phone. Its queries come
    /// back from every interface it has — a Docker bridge, a VPN — so
    /// any address of its own is left out: one it can bind to.
    fn foreign(&self, ip: IpAddr) -> bool {
        !ip.is_loopback() && Some(ip) != self.lan && std::net::UdpSocket::bind((ip, 0)).is_err()
    }

    fn tell(&mut self, reach: Reach) -> Option<Reach> {
        if self.told.as_ref() == Some(&reach) {
            return None;
        }
        self.told = Some(reach.clone());
        Some(reach)
    }

    fn asked(&mut self, from: IpAddr, now: std::time::Instant) -> Option<Reach> {
        if !self.foreign(from) || self.reached {
            return None;
        }
        self.asked.entry(from).or_insert(now);
        match self.told {
            None => self.tell(Reach::Seen { from: from.to_string() }),
            _ => None,
        }
    }

    /// `connected`: who holds a connection to the port now, if that can be
    /// read at all.
    fn looked(&mut self, connected: Option<&[IpAddr]>, now: std::time::Instant, blocked: impl Fn(IpAddr) -> Reach) -> Option<Reach> {
        let connected = connected?;
        if self.reached {
            return None;
        }
        if let Some(&from) = connected.iter().find(|&&ip| self.foreign(ip)) {
            self.reached = true;
            return self.tell(Reach::Reached { from: from.to_string() });
        }
        let waited = self.asked.iter().filter(|(_, at)| now.duration_since(**at) >= PATIENCE).map(|(ip, _)| *ip).min()?;
        self.tell(blocked(waited))
    }
}

/// Watch until dropped, telling each change. Never returns.
#[cfg(target_os = "linux")]
pub async fn watch(port: u16, lan: Option<IpAddr>, mut tell: impl FnMut(Reach)) {
    // without it, nobody is ever seen asking: the plain help stays
    let mdns = listen_mdns(lan).ok();
    let firewall = Firewall::detect();
    let blocked = |from: IpAddr| Reach::Blocked { from: from.to_string(), firewall, command: firewall.command(port, lan) };
    let mut watch = Watch::new(lan);
    let mut tick = tokio::time::interval(std::time::Duration::from_millis(200));
    let mut packet = [0u8; 1500];
    loop {
        let change = tokio::select! {
            got = async {
                match &mdns {
                    Some(socket) => socket.recv_from(&mut packet).await,
                    None => std::future::pending().await,
                }
            } => match got {
                Ok((n, from)) if asks_for_spotify(&packet[..n]) => watch.asked(from.ip(), std::time::Instant::now()),
                _ => None,
            },
            _ = tick.tick() => watch.looked(peers(port).as_deref(), std::time::Instant::now(), blocked),
        };
        if let Some(reach) = change {
            tell(reach);
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub async fn watch(_port: u16, _lan: Option<IpAddr>, _tell: impl FnMut(Reach)) {
    std::future::pending::<()>().await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    /// A query for one name, as a phone sends it.
    fn query(name: &str) -> Vec<u8> {
        let mut packet = vec![0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
        for label in name.split('.') {
            packet.push(label.len() as u8);
            packet.extend(label.as_bytes());
        }
        packet.extend([0, 0, 12, 0, 1]);
        packet
    }

    #[test]
    fn a_query_for_spotify_is_recognized() {
        assert!(asks_for_spotify(&query("_spotify-connect._tcp.local")));
        assert!(!asks_for_spotify(&query("_googlecast._tcp.local")));
        let mut answer = query("_spotify-connect._tcp.local");
        answer[2] = 0x84;
        assert!(!asks_for_spotify(&answer));
    }

    #[test]
    fn a_second_question_by_pointer_is_read() {
        // first question `_tcp.local`, the second `_spotify-connect` + a
        // pointer to it
        let mut packet = vec![0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0];
        packet.extend([4]);
        packet.extend(b"_tcp");
        packet.extend([5]);
        packet.extend(b"local");
        packet.extend([0, 0, 12, 0, 1]);
        packet.extend([16]);
        packet.extend(b"_spotify-connect");
        packet.extend([0xC0, 12, 0, 12, 0, 1]);
        assert!(asks_for_spotify(&packet));
    }

    #[test]
    fn the_kernel_tables_give_the_peers_of_the_port() {
        // 57500 = E09C; 192.168.1.20 mapped in tcp6, listening line left out
        let ip = u32::from_ne_bytes([192, 168, 1, 20]);
        let ffff = u32::from_ne_bytes([0, 0, 0xFF, 0xFF]);
        let table = format!(
            "  sl  local_address                         remote_address                        st\n\
             0: 00000000000000000000000000000000:E09C 00000000000000000000000000000000:0000 0A\n\
             1: 0000000000000000{ffff:08X}0F01A8C0:E09C 0000000000000000{ffff:08X}{ip:08X}:A0C8 01\n\
             2: 0000000000000000{ffff:08X}0F01A8C0:1F90 0000000000000000{ffff:08X}{ip:08X}:A0C9 01\n"
        );
        assert_eq!(peers_in(&table, 57500), vec!["192.168.1.20".parse::<IpAddr>().unwrap()]);
    }

    #[test]
    fn asked_and_never_connected_is_blocked_then_reached() {
        let lan: IpAddr = "192.168.1.15".parse().unwrap();
        let phone: IpAddr = "192.0.2.20".parse().unwrap();
        let blocked = |from: IpAddr| Reach::Blocked { from: from.to_string(), firewall: Firewall::Ufw, command: None };
        let mut watch = Watch::new(Some(lan));
        let start = Instant::now();
        assert_eq!(watch.asked(lan, start), None, "this computer is not the phone");
        assert_eq!(watch.asked(phone, start), Some(Reach::Seen { from: phone.to_string() }));
        assert_eq!(watch.looked(Some(&[]), start + Duration::from_secs(2), blocked), None);
        assert_eq!(watch.looked(Some(&[]), start + PATIENCE, blocked), Some(blocked(phone)));
        assert_eq!(watch.looked(Some(&[]), start + PATIENCE * 2, blocked), None, "told once");
        assert_eq!(watch.looked(Some(&[phone]), start + PATIENCE * 3, blocked), Some(Reach::Reached { from: phone.to_string() }));
    }

    #[test]
    fn this_computers_own_queries_are_not_the_phone() {
        // the container's own address, as a Docker bridge would relay it
        let own = std::net::UdpSocket::bind("0.0.0.0:0").and_then(|s| { s.connect("192.0.2.1:9")?; s.local_addr() }).unwrap().ip();
        let mut watch = Watch::new(None);
        assert_eq!(watch.asked(own, Instant::now()), None);
    }

    #[test]
    fn unreadable_tables_never_blame_a_firewall() {
        let phone: IpAddr = "192.0.2.20".parse().unwrap();
        let mut watch = Watch::new(None);
        let start = Instant::now();
        watch.asked(phone, start);
        let blocked = |from: IpAddr| Reach::Blocked { from: from.to_string(), firewall: Firewall::Unknown, command: None };
        assert_eq!(watch.looked(None, start + PATIENCE * 2, blocked), None);
    }

    #[test]
    fn the_rule_names_the_private_block() {
        let at = |ip: &str| Some(ip.parse::<IpAddr>().unwrap());
        assert_eq!(
            Firewall::Ufw.command(57500, at("10.1.2.3")).unwrap(),
            "sudo ufw allow from 10.0.0.0/8 to any port 57500 proto tcp comment 'forkstify'"
        );
        assert!(Firewall::Ufw.command(57500, at("172.20.0.5")).unwrap().contains("172.16.0.0/12"));
        assert!(Firewall::Ufw.command(57500, at("192.168.1.15")).unwrap().contains("192.168.0.0/16"));
        assert_eq!(Firewall::Unknown.command(57500, None), None);
    }
}
