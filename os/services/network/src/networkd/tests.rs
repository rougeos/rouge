// SPDX-License-Identifier: MIT
//! What is taken of what networkd says, of the files, and of the program.

use std::os::unix::net::UnixListener;

use super::*;

/// As networkd 261 describes a wired card, with most of its fields left out.
const WIRED: &str = r#"{"Index":2,"Name":"enp1s0","Type":"ether","CarrierState":"carrier","OperationalState":"routable",
"Addresses":[{"Family":2,"Address":[10,0,0,5],"ScopeString":"global"},{"Family":10,"Address":[253,0,0,0,0,0,0,0,0,0,0,0,0,0,0,5]},
{"Family":10,"Address":[254,128,0,0,0,0,0,0,0,0,0,0,0,0,0,1]},{"Family":2,"Address":[169,254,1,2]},{"Family":2,"Address":[1,2]}],"DNS":[]}"#;

#[test]
fn a_wired_card_and_what_is_none() {
    let read = card(2, WIRED).unwrap();
    assert_eq!((read.number, read.name.as_str(), read.has_carrier), (2, "enp1s0", true));
    assert_eq!(read.addresses, ["10.0.0.5".parse::<IpAddr>().unwrap(), "fd00::5".parse().unwrap()]);
    let is_card = |from: &str, to: &str| card(2, &WIRED.replace(from, to)).is_some();
    assert!(!is_card(r#""ether""#, r#""wlan""#));
    assert!(!is_card(r#""Type":"ether""#, r#""Type":"ether","Kind":"bridge""#));
    for name in ["", "en p", "a*", "!eth0", "0123456789012345", "a\\n"] {
        assert!(!is_card(r#""enp1s0""#, &format!(r#""{name}""#)), "{name}");
    }
    assert!(card(2, "not json").is_none());
    assert!(card(2, &format!("{}{}", WIRED, " ".repeat(MOST))).is_none());
    assert!(!card(2, &WIRED.replace(r#""CarrierState":"carrier""#, r#""CarrierState":"no-carrier""#)).unwrap().has_carrier);
}

#[test]
fn whose_each_place_is() {
    let folder = std::env::temp_dir().join(format!("rouge-network-slots-{}", std::process::id()));
    for (slot, text) in [(1, "[Match]\nName=\nName=enp1\n\n[DHCPv4]\n"), (3, "[Match]\nName=\nName=usb0\n"), (4, "junk")] {
        let d = folder.join(format!("50-rouge-cable-{slot}.network.d"));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("10-rouge.conf"), text).unwrap();
    }
    let got = slots(&folder);
    assert_eq!(got[0].as_deref(), Some("enp1"));
    assert_eq!(got[2].as_deref(), Some("usb0"));
    assert_eq!(got.iter().flatten().count(), 2);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn only_ok_is_done() {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    for (i, (answer, is_done)) in [("ok\n", true), ("no too soon\n", false), ("ok", false), ("", false), ("ok\nmore", false)].into_iter().enumerate() {
        let path = std::env::temp_dir().join(format!("rouge-network-program-{}-{i}", std::process::id()));
        let listener = UnixListener::bind(&path).unwrap();
        let other = std::thread::spawn(move || {
            use std::io::{Read, Write};
            let (mut s, _) = listener.accept().unwrap();
            let mut line = [0; 64];
            let n = s.read(&mut line).unwrap();
            s.write_all(answer.as_bytes()).unwrap();
            line[..n].to_vec()
        });
        assert_eq!(runtime.block_on(ask(&path, Ask::Give { card: 2, slot: 1 })), is_done, "{answer:?}");
        assert_eq!(other.join().unwrap(), b"give 2 1\n");
        std::fs::remove_file(path).unwrap();
    }
}
