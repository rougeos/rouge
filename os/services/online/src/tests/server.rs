// SPDX-License-Identifier: MIT
//! The file that names our servers.

use super::*;

const ROOT: &str = "-----BEGIN CERTIFICATE-----\nAA==\n-----END CERTIFICATE-----\n";
const HEAD: &str = "# Ours.\nname online.example\n\naddress 203.0.113.7\naddress 2001:db8::7\nuntil 2028-06-30\n";

fn parse(text: &str) -> Option<Server> {
    Server::parse(text, Path::new("/x"))
}

#[test]
fn a_whole_file() {
    let server = parse(&format!("{HEAD}{ROOT}")).unwrap();
    assert_eq!(server.name, "online.example");
    assert_eq!(server.addresses, ["203.0.113.7", "2001:db8::7"].map(|a| a.parse::<IpAddr>().unwrap()));
    // `date -ud 2028-06-30 +%s`, in days.
    assert_eq!(server.until, 1_845_936_000 / 86_400);
    let one = parse(&format!("name a\naddress 203.0.113.7\nuntil 2000-03-01\n{ROOT}")).unwrap();
    assert_eq!((one.addresses.len(), one.until), (1, 951_868_800 / 86_400));
}

#[test]
fn a_file_that_is_not_whole_is_not_used() {
    // No roots; then a line less, one twice, one too many, one unknown.
    assert_eq!(parse(HEAD), None);
    for (from, to) in [
        ("name online.example\n", ""),
        ("address 203.0.113.7\naddress 2001:db8::7\n", ""),
        ("until 2028-06-30\n", ""),
        ("name", "name other.example\nname"),
        ("until", "until 2027-01-01\nuntil"),
        ("until", "address 203.0.113.8\nuntil"),
        ("2001:db8::7", "203.0.113.7"),
        ("until", "port 80\nuntil"),
        ("name online.example", "name"),
        ("online.example", "Online example"),
        ("203.0.113.7", "online.example"),
        ("203.0.113.7", "203.0.113.7:80"),
        ("2028-06-30", "2028-06"),
        ("2028-06-30", "2028-13-01"),
        ("2028-06-30", "2028-06-30-01"),
        ("2028-06-30", "soon"),
    ] {
        let text = format!("{HEAD}{ROOT}").replacen(from, to, 1);
        assert_eq!(parse(&text), None, "{text}");
    }
}

/// The unit's own lines with this name.
fn lines<'a>(unit: &'a str, name: &str) -> Vec<&'a str> {
    unit.lines().filter_map(|l| l.strip_prefix(name)?.strip_prefix('=')).flat_map(str::split_whitespace).collect()
}

/// The unit lets the program speak to nobody's address and to the servers in the
/// file, and to no other: a service may bring no drop-in, so both name them.
fn is_one(unit: &str, file: Option<&str>) -> bool {
    let Some(mut named) = file.map_or(Some(Vec::new()), |text| parse(text).map(|s| s.addresses)) else { return false };
    named.push(NOBODY);
    let mut allowed: Vec<IpAddr> = lines(unit, "IPAddressAllow").iter().map(|a| a.parse().expect("an address alone")).collect();
    named.sort();
    allowed.sort();
    allowed == named && lines(unit, "IPAddressDeny") == ["any"]
}

#[test]
fn the_unit_and_the_file_name_the_same_addresses() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let unit = std::fs::read_to_string(folder.join("units/rouge-online-ask@.service")).unwrap();
    // There is none until our server is there (README.md).
    let file = std::fs::read_to_string(folder.join("server")).ok();
    assert!(is_one(&unit, file.as_deref()), "units/rouge-online-ask@.service and server name different addresses");

    let file = format!("{HEAD}{ROOT}");
    let unit = |allow: &str| format!("[Service]\nIPAddressDeny=any\nIPAddressAllow={allow}\n");
    assert!(is_one(&unit("192.0.2.1"), None) && is_one(&unit("192.0.2.1 203.0.113.7\nIPAddressAllow=2001:db8::7"), Some(&file)));
    for (allow, file) in [
        ("192.0.2.1 203.0.113.7", None),
        ("192.0.2.1", Some(&*file)),
        ("192.0.2.1 203.0.113.7", Some(&*file)),
        ("192.0.2.1 203.0.113.7 2001:db8::7 203.0.113.8", Some(&*file)),
        ("203.0.113.7 2001:db8::7", Some(&*file)),
        ("192.0.2.1", Some(HEAD)),
    ] {
        assert!(!is_one(&unit(allow), file), "{allow}");
    }
}

/// An address is ours until that day and may be anybody's after it.
#[test]
fn after_its_last_day_it_counts_as_absent() {
    let path = std::env::temp_dir().join(format!("rouge-online-server-{}", std::process::id()));
    let read = |day: &str| {
        std::fs::write(&path, format!("{HEAD}{ROOT}").replace("2028-06-30", day)).unwrap();
        Server::read(&path)
    };
    // Two days, so that midnight does not matter.
    let day = |ago: i64| {
        let text = std::process::Command::new("date").args(["-u", "-d", &format!("{ago} days ago"), "+%F"]).output().unwrap().stdout;
        String::from_utf8(text).unwrap().trim().to_string()
    };
    assert!(read(&day(-1)).is_some());
    assert!(read(&day(2)).is_none());
    std::fs::remove_file(&path).unwrap();
    assert!(Server::read(&path).is_none());
}
