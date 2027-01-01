//! One lookup, asked of the system's resolver service by its own interface
//! (org.freedesktop.resolve1): DNS only, since the service also answers names of the local network,
//! with no search domain and nothing it makes up itself. Not the C library's lookup, which parses
//! DNS answers in the asking process when the service is down.
use std::net::IpAddr;
use std::time::Duration;

use zbus::Connection;

/// The service's flags (sd-resolved.h): DNS; no search domain; nothing synthesized (/etc/hosts,
/// this machine's names); nothing from the local network's zone; no local trust anchors. And no
/// DNSSEC check: nothing here relies on one, and a failed one leaves the name in the journal.
const FLAGS: u64 = 1 | 1 << 8 | 1 << 10 | 1 << 11 | 1 << 13 | 1 << 14;
const AF_INET: i32 = 2;
const AF_INET6: i32 = 10;

type Reply = (Vec<(i32, i32, Vec<u8>)>, String, u64);

pub fn of_system(name: &str, limit: Duration) -> Vec<IpAddr> {
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread().enable_all().build() else { return Vec::new() };
    let asked = async {
        let conn = Connection::system().await?;
        let name_of = Some("org.freedesktop.resolve1");
        let path = "/org/freedesktop/resolve1";
        let manager = Some("org.freedesktop.resolve1.Manager");
        // Interface 0 is any, family 0 both.
        let reply = conn.call_method(name_of, path, manager, "ResolveHostname", &(0i32, name, 0i32, FLAGS)).await?;
        reply.body().deserialize::<Reply>()
    };
    let reply = runtime.block_on(async { tokio::time::timeout(limit, asked).await });
    let Ok(Ok((found, _, _))) = reply else { return Vec::new() };
    found.into_iter().filter_map(|(_, family, bytes)| address(family, &bytes)).collect()
}

fn address(family: i32, bytes: &[u8]) -> Option<IpAddr> {
    match family {
        AF_INET => <[u8; 4]>::try_from(bytes).ok().map(IpAddr::from),
        AF_INET6 => <[u8; 16]>::try_from(bytes).ok().map(IpAddr::from),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_by_its_family_and_length() {
        assert_eq!(address(AF_INET, &[1, 2, 3, 4]), Some("1.2.3.4".parse().unwrap()));
        assert_eq!(address(AF_INET6, &[0; 16]), Some("::".parse().unwrap()));
        assert_eq!(address(AF_INET, &[0; 16]), None);
        assert_eq!(address(AF_INET6, &[0; 4]), None);
        assert_eq!(address(0, &[0; 4]), None);
    }
}
