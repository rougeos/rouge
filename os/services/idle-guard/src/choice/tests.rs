// SPDX-License-Identifier: MIT
use std::sync::Arc;

use super::*;

/// A unit that writes the state it is told to, or fails.
fn choice(name: &str, state: &str, result: Result<(), i32>) -> (Choice, Arc<Mutex<Vec<String>>>) {
    let file = std::env::temp_dir().join(format!("rouge-start-choice-{name}-{}", std::process::id()));
    std::fs::write(&file, state).unwrap();
    let orders = Arc::new(Mutex::new(Vec::new()));
    let heard = orders.clone();
    let run: Run = Box::new(move |order| {
        heard.lock().unwrap().push(order.to_string());
        if order == "look" { Ok(()) } else { result }
    });
    (Choice::with(file, disks(name), run), orders)
}

/// The kernel's and udev's lists with one disk, of one partition 1a2b3c4d.
fn disks(name: &str) -> Disks {
    let root = std::env::temp_dir().join(format!("rouge-start-disks-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let (all, block, udev) = (root.join("devices/sdb"), root.join("block"), root.join("udev"));
    for folder in [&all.join("sdb1"), &all.join("device"), &block, &udev] {
        std::fs::create_dir_all(folder).unwrap();
    }
    std::fs::write(all.join("device/model"), "Old\u{202e} Disk\n").unwrap();
    std::fs::write(all.join("sdb1/dev"), "8:17\n").unwrap();
    std::os::unix::fs::symlink(all.join("sdb1"), block.join("sdb1")).unwrap();
    std::fs::write(udev.join("b8:17"), "E:ID_PART_ENTRY_UUID=1a2b3c4d-1111-2222-3333-444444444444\n").unwrap();
    Disks { block, udev }
}

const TWO: &str = r#"{"windows":["auto-windows","auto-windows-1a2b3c4d"],"default":null,"seconds":5}"#;

fn reply(a: Answer) -> serde_json::Value {
    let Answer::Reply(r) = a else { panic!("{a:?}") };
    serde_json::from_str(&r).unwrap()
}

fn set(c: &Choice, id: &str, may: bool) -> Answer {
    c.answer("SetDefault", Some(id), None, false, &|| may)
}

#[test]
fn what_is_read() {
    let (c, _) = choice("read", TWO, Ok(()));
    let got = reply(c.answer("Get", None, None, false, &|| false))["parameters"].clone();
    assert_eq!(got["default"], "ours");
    assert_eq!(got["seconds"], 5);
    assert_eq!(got["may_set"], false);
    assert_eq!(got["default_is_gone"], false);
    let ids: Vec<_> = got["systems"].as_array().unwrap().iter().map(|s| (s["id"].clone(), s["other_disk"].clone())).collect();
    assert_eq!(ids, [(json!("ours"), json!(false)), (json!("auto-windows"), json!(false)), (json!("auto-windows-1a2b3c4d"), json!(true))]);
    assert_eq!(got["systems"][2]["disk"], "Old Disk");
    assert_eq!(got["systems"][1]["disk"], "");
    let (c, _) = choice("gone", r#"{"windows":[],"default":"auto-windows-1a2b3c4d","seconds":3}"#, Ok(()));
    let got = reply(c.answer("Get", None, None, false, &|| true))["parameters"].clone();
    assert_eq!((got["default"].clone(), got["default_is_gone"].clone()), (json!("ours"), json!(true)));
    assert_eq!(got["systems"].as_array().unwrap().len(), 1);
}

#[test]
fn a_disk_taken_out_leaves_the_list_and_comes_back() {
    let (c, orders) = choice("pulled", r#"{"windows":["auto-windows-1a2b3c4d"],"default":"auto-windows-1a2b3c4d","seconds":5}"#, Ok(()));
    let get = || reply(c.answer("Get", None, None, false, &|| true))["parameters"].clone();
    let watch = c.disks.watch().expect("a watch");
    let record = c.disks.udev.join("b8:17");
    let kept = std::fs::read(&record).unwrap();
    assert_eq!((get()["default"].clone(), get()["default_is_gone"].clone()), (json!("auto-windows-1a2b3c4d"), json!(false)));
    std::fs::remove_file(&record).unwrap();
    let mut events = [0u8; 4096];
    // SAFETY: reads into our own buffer; the descriptor does not block.
    assert!(unsafe { libc::read(watch.as_raw_fd(), events.as_mut_ptr().cast(), events.len()) } > 0);
    assert_eq!(get()["systems"].as_array().unwrap().len(), 1);
    assert_eq!((get()["default"].clone(), get()["default_is_gone"].clone()), (json!("ours"), json!(true)));
    assert_eq!(set(&c, "auto-windows-1a2b3c4d", true), error("NotListed"));
    assert!(orders.lock().unwrap().is_empty());
    assert_eq!(reply(set(&c, "ours", true))["parameters"], json!({}));
    std::fs::write(&record, kept).unwrap();
    assert_eq!(get()["systems"].as_array().unwrap().len(), 2);
}

#[test]
fn a_disks_name_is_printable_and_short() {
    assert_eq!(shown(" a\u{7}b\u{2066}\n"), "ab");
    assert_eq!(shown(&"x".repeat(200)).len(), 64);
}

#[test]
fn a_wrong_caller_orders_nothing() {
    let (c, orders) = choice("caller", TWO, Ok(()));
    assert_eq!(set(&c, "auto-windows", false), error("NotAllowed"));
    assert_eq!(c.answer("SetSeconds", None, Some(3), false, &|| false), error("NotAllowed"));
    assert!(orders.lock().unwrap().is_empty());
}

#[test]
fn only_a_word_of_the_list_reaches_the_unit() {
    let (c, orders) = choice("words", TWO, Ok(()));
    for id in ["auto-windows-00000000", "auto-windows-1A2B3C4D", "x", "ours.service", "auto-windows x", "../ours", ""] {
        assert_eq!(set(&c, id, true), error("NotListed"), "{id}");
    }
    for n in [0, 61, u64::MAX] {
        assert_eq!(c.answer("SetSeconds", None, Some(n), false, &|| true), error("InvalidParameter"));
    }
    assert_eq!(c.answer("SetDefault", Some("ours"), Some(3), false, &|| true), error("InvalidParameter"));
    assert!(orders.lock().unwrap().is_empty());
    assert_eq!(reply(set(&c, "auto-windows-1a2b3c4d", true))["parameters"], json!({}));
    assert_eq!(reply(c.answer("SetSeconds", None, Some(3), false, &|| true))["parameters"], json!({}));
    assert_eq!(*orders.lock().unwrap(), ["default-auto-windows-1a2b3c4d", "seconds-3"]);
}

#[test]
fn what_the_unit_says() {
    let (c, _) = choice("disk", TWO, Err(DISK_GONE));
    assert_eq!(set(&c, "auto-windows-1a2b3c4d", true), error("DiskGone"));
    let (c, _) = choice("listed", TWO, Err(NOT_LISTED));
    assert_eq!(set(&c, "auto-windows", true), error("NotListed"));
    // Failed only after what holds was read again.
    let (c, orders) = choice("failed", TWO, Err(1));
    assert_eq!(set(&c, "auto-windows", true), error("Failed"));
    assert_eq!(*orders.lock().unwrap(), ["default-auto-windows", "look"]);
    let (c, _) = choice("held", r#"{"windows":["auto-windows"],"default":"auto-windows","seconds":5}"#, Err(1));
    assert_eq!(reply(set(&c, "auto-windows", true))["parameters"], json!({}));
}
