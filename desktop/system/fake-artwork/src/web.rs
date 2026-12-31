//! The web, for the checks: the names come from a file, the server is on this machine whatever
//! address was judged, and what was asked is written down. The rules on an address are the program's.
use std::io::Write;
use std::net::{IpAddr, TcpStream};
use std::process::ExitCode;
use std::time::Duration;

use kit_artwork::web::{Web, client::Settings, public};

/// The first argument of the client run: the certificates, then the Landlock version it asks for.
pub fn client(arguments: &[String]) -> ExitCode {
    let [certificates, landlock] = arguments else { return ExitCode::FAILURE };
    let Ok(landlock) = landlock.parse() else { return ExitCode::FAILURE };
    kit_artwork::web::client::run(Settings { certificates: vec![certificates.into()], landlock })
}

pub fn stand_in() -> Web {
    let variable = |name: &str| std::env::var_os(name).unwrap_or_default();
    Web {
        resolve,
        is_public: public::is_public,
        is_default_route: |ip| !is_listed("KIT_FAKE_NO_ROUTE", ip),
        connect,
        client: std::env::current_exe().unwrap_or_default(),
        client_args: vec![kit_artwork::web::client::ARGUMENT.into(), variable("KIT_FAKE_CA"), variable("KIT_FAKE_LANDLOCK")],
    }
}

/// Whether the variable, addresses with spaces between, holds `ip`.
fn is_listed(variable: &str, ip: IpAddr) -> bool {
    std::env::var(variable).is_ok_and(|list| list.split_whitespace().any(|one| one.parse() == Ok(ip)))
}

fn note(variable: &str, line: &str) {
    let Some(path) = std::env::var_os(variable) else { return };
    if let Ok(mut file) = std::fs::OpenOptions::new().append(true).create(true).open(path) {
        let _ = writeln!(file, "{line}");
    }
}

/// `KIT_FAKE_DNS` is a file with a line a name, the name and its addresses. `KIT_FAKE_LOOKUPS` gets
/// each name asked.
fn resolve(name: &str) -> Vec<IpAddr> {
    note("KIT_FAKE_LOOKUPS", name);
    let names = std::env::var_os("KIT_FAKE_DNS").and_then(|path| std::fs::read_to_string(path).ok()).unwrap_or_default();
    let line = names.lines().map(str::split_whitespace).find_map(|mut words| (words.next() == Some(name)).then_some(words));
    line.map(|words| words.filter_map(|word| word.parse().ok()).collect()).unwrap_or_default()
}

/// The address is written down, and the connection is to the check's server, whatever it is.
/// An address listed in `KIT_FAKE_DEAD` does not take it.
fn connect(ip: IpAddr, limit: Duration) -> Option<TcpStream> {
    note("KIT_FAKE_CONNECTS", &ip.to_string());
    if is_listed("KIT_FAKE_DEAD", ip) {
        return None;
    }
    let port: u16 = std::env::var("KIT_FAKE_PORT").ok()?.parse().ok()?;
    TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), limit).ok()
}
