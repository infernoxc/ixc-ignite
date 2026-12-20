//! DNS speed test and switch (port of DnsKit in Feature_Dns.cs). Backup key `dns_backup` = `<adapter guid>|<old static servers>`.

use crate::core::{Settings, powershell, ps_quote, record, reg};
use std::net::UdpSocket;
use std::time::{Duration, Instant};

const DOMAINS: &[&str] = &["google.com", "youtube.com", "steampowered.com", "kick.com", "twitch.tv", "discord.com", "microsoft.com", "pubg.com"];

#[derive(Debug, Clone)]
pub struct DnsChoice {
    pub name: String,
    pub servers: Vec<String>,
    pub ms: f64,
    pub answered: usize,
    pub sent: usize,
}

#[derive(Debug, Clone)]
pub struct Nic {
    pub id: String,
    pub name: String,
    pub dns: Vec<String>,
}

#[cfg(windows)]
pub fn active_nic() -> Option<Nic> {
    use windows::Win32::NetworkManagement::IpHelper::*;
    use windows::Win32::Networking::WinSock::{AF_INET, AF_UNSPEC, SOCKADDR_IN};
    unsafe {
        let mut len = 0u32;
        let flags = GAA_FLAG_INCLUDE_GATEWAYS | GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST;
        GetAdaptersAddresses(AF_UNSPEC.0 as u32, flags, None, None, &mut len);
        if len == 0 {
            return None;
        }
        let mut buf = vec![0u8; len as usize + 1024];
        let p = buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH;
        if GetAdaptersAddresses(AF_UNSPEC.0 as u32, flags, None, Some(p), &mut len) != 0 {
            return None;
        }
        let v4 = |sa: *const windows::Win32::Networking::WinSock::SOCKADDR| -> Option<std::net::Ipv4Addr> {
            if sa.is_null() || (*sa).sa_family != AF_INET {
                return None;
            }
            let a = &*(sa as *const SOCKADDR_IN);
            Some(std::net::Ipv4Addr::from(u32::from_be(a.sin_addr.S_un.S_addr)))
        };
        let mut cur = p;
        while !cur.is_null() {
            let a = &*cur;
            cur = a.Next;
            if a.OperStatus.0 != 1 || (a.IfType != 6 && a.IfType != 71) {
                continue;
            }
            let mut g = a.FirstGatewayAddress;
            let mut has_gw = false;
            while !g.is_null() {
                if let Some(ip) = v4((*g).Address.lpSockaddr) {
                    if !ip.is_unspecified() {
                        has_gw = true;
                    }
                }
                g = (*g).Next;
            }
            if !has_gw {
                continue;
            }
            let mut dns = vec![];
            let mut d = a.FirstDnsServerAddress;
            while !d.is_null() {
                if let Some(ip) = v4((*d).Address.lpSockaddr) {
                    dns.push(ip.to_string());
                }
                d = (*d).Next;
            }
            return Some(Nic { id: a.AdapterName.to_string().unwrap_or_default(), name: a.FriendlyName.to_string().unwrap_or_default(), dns });
        }
        None
    }
}
#[cfg(not(windows))]
pub fn active_nic() -> Option<Nic> {
    None
}

/// A standard DNS "A record" question.
pub fn query(id: u16, host: &str) -> Vec<u8> {
    let mut q = vec![(id >> 8) as u8, id as u8, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    for part in host.split('.') {
        q.push(part.len() as u8);
        q.extend_from_slice(part.as_bytes());
    }
    q.extend_from_slice(&[0, 0, 1, 0, 1]);
    q
}

/// Reply time in ms, or -1 when there was no good answer within 1.2 s.
pub fn ask(server: &str, host: &str, id: u16) -> f64 {
    let f = || -> std::io::Result<f64> {
        let u = UdpSocket::bind("0.0.0.0:0")?;
        u.set_read_timeout(Some(Duration::from_millis(1200)))?;
        u.connect((server, 53))?;
        let q = query(id, host);
        let t = Instant::now();
        u.send(&q)?;
        let mut a = [0u8; 1500];
        let n = u.recv(&mut a)?;
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        if n < 12 || a[0] != q[0] || a[1] != q[1] || a[3] & 15 != 0 {
            return Ok(-1.0);
        }
        Ok(ms)
    };
    f().unwrap_or(-1.0)
}

pub fn median_or_none(mut ok: Vec<f64>, sent: usize) -> f64 {
    ok.sort_by(|a, b| a.total_cmp(b));
    if !ok.is_empty() && ok.len() >= sent * 3 / 4 { ok[ok.len() / 2] } else { -1.0 }
}

pub fn measure(c: &mut DnsChoice) {
    let mut ok = vec![];
    let mut id = 1000u16;
    c.sent = 0;
    for _ in 0..3 {
        for d in DOMAINS {
            c.sent += 1;
            let ms = ask(&c.servers[0], d, id);
            id += 1;
            if ms >= 0.0 {
                ok.push(ms);
            }
        }
    }
    c.answered = ok.len();
    c.ms = median_or_none(ok, c.sent);
}

pub fn choices(n: Option<&Nic>) -> Vec<DnsChoice> {
    let mk = |name: &str, s: &[&str]| DnsChoice { name: name.into(), servers: s.iter().map(|x| x.to_string()).collect(), ms: -1.0, answered: 0, sent: 0 };
    let mut l = vec![];
    if let Some(n) = n {
        if !n.dns.is_empty() {
            l.push(DnsChoice { name: "Your current DNS".into(), servers: n.dns.clone(), ms: -1.0, answered: 0, sent: 0 });
        }
    }
    l.push(mk("Cloudflare", &["1.1.1.1", "1.0.0.1"]));
    l.push(mk("Google", &["8.8.8.8", "8.8.4.4"]));
    l.push(mk("Quad9", &["9.9.9.9", "149.112.112.112"]));
    l.push(mk("OpenDNS", &["208.67.222.222", "208.67.220.220"]));
    l
}

/// The clearly faster choice (5 ms and 20% better than the current one), or None.
pub fn better(l: &[DnsChoice]) -> Option<DnsChoice> {
    let cur = l.iter().find(|x| x.name == "Your current DNS");
    let best = l.iter().filter(|x| x.name != "Your current DNS" && x.ms >= 0.0).min_by(|a, b| a.ms.total_cmp(&b.ms))?;
    match cur {
        None => Some(best.clone()),
        Some(c) if c.ms < 0.0 => Some(best.clone()),
        Some(c) if c.servers[0] == best.servers[0] => None,
        Some(c) => {
            if c.ms - best.ms >= 5.0 && best.ms <= c.ms * 0.8 {
                Some(best.clone())
            } else {
                None
            }
        }
    }
}

fn static_dns(id: &str) -> String {
    reg::read_string(reg::Hive::Hklm, &format!(r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\{id}"), "NameServer").unwrap_or_default()
}

#[cfg(windows)]
fn flush() {
    #[link(name = "dnsapi")]
    unsafe extern "system" {
        fn DnsFlushResolverCache() -> u32;
    }
    unsafe {
        DnsFlushResolverCache();
    }
}
#[cfg(not(windows))]
fn flush() {}

pub fn safe_guid(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|c| c.is_ascii_hexdigit() || "{}-".contains(c))
}

/// Same Windows call as 1.x (Win32_NetworkAdapterConfiguration.SetDNSServerSearchOrder). Empty = automatic (DHCP).
fn set_order(id: &str, servers: &[String]) -> Result<(), String> {
    if !safe_guid(id) || servers.iter().any(|s| s.parse::<std::net::Ipv4Addr>().is_err()) {
        return Err("Unexpected adapter or server address".into());
    }
    let arg = if servers.is_empty() { "$null".to_string() } else { format!("[string[]]@({})", servers.iter().map(|s| ps_quote(s)).collect::<Vec<_>>().join(",")) };
    let ps = format!(
        "$c = Get-CimInstance Win32_NetworkAdapterConfiguration -Filter \"SettingID='{id}'\"; if (-not $c) {{ 'NOADAPTER'; exit }}; $r = Invoke-CimMethod -InputObject $c -MethodName SetDNSServerSearchOrder -Arguments @{{DNSServerSearchOrder={arg}}}; 'RC ' + $r.ReturnValue"
    );
    let r = powershell(&ps, 30000);
    flush();
    let out = r.out.trim();
    if out.contains("NOADAPTER") {
        return Err("Network adapter not found".into());
    }
    match out.rsplit("RC ").next().and_then(|x| x.trim().parse::<u32>().ok()) {
        Some(rc) if rc <= 1 => Ok(()),
        Some(rc) => Err(format!("Windows returned error {rc}")),
        None => Err(format!("Windows did not answer. {}", r.err.trim())),
    }
}

pub fn has_backup() -> bool {
    !Settings::get("dns_backup", "").is_empty()
}

pub fn apply(servers: &[String]) -> Result<(), String> {
    let n = active_nic().ok_or("No active network adapter")?;
    if !has_backup() {
        Settings::set("dns_backup", &format!("{}|{}", n.id, static_dns(&n.id)));
    }
    set_order(&n.id, servers)?;
    record(format!("DNS set to {}", servers.join(", ")));
    Ok(())
}

pub fn restore() -> Result<(), String> {
    let b = Settings::get("dns_backup", "");
    let parts: Vec<&str> = b.split('|').collect();
    if parts.len() != 2 {
        return Err("Nothing to restore".into());
    }
    let old: Vec<String> = parts[1].split([',', ' ']).filter(|s| !s.is_empty()).map(|s| s.to_string()).collect();
    set_order(parts[0], &old)?;
    Settings::set("dns_backup", "");
    record(format!("DNS put back to {}", if old.is_empty() { "automatic".into() } else { old.join(", ") }));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn c(name: &str, s: &str, ms: f64) -> DnsChoice {
        DnsChoice { name: name.into(), servers: vec![s.into()], ms, answered: 0, sent: 0 }
    }
    #[test]
    fn dns_rules() {
        let q = query(0x1234, "a.bc");
        assert_eq!(q, vec![0x12, 0x34, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, b'a', 2, b'b', b'c', 0, 0, 1, 0, 1]);
        assert_eq!(median_or_none(vec![5.0, 1.0, 3.0], 4), 3.0);
        assert_eq!(median_or_none(vec![5.0], 4), -1.0);
        assert!(better(&[c("Your current DNS", "192.168.1.1", 49.0), c("Cloudflare", "1.1.1.1", 19.0)]).is_some());
        assert!(better(&[c("Your current DNS", "192.168.1.1", 22.0), c("Cloudflare", "1.1.1.1", 19.0)]).is_none());
        assert!(better(&[c("Your current DNS", "1.1.1.1", 30.0), c("Cloudflare", "1.1.1.1", 10.0)]).is_none());
        assert!(safe_guid("{4D36E972-E325-11CE-BFC1-08002BE10318}") && !safe_guid("x' or 1=1"));
    }
}
