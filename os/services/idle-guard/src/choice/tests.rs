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

fn call(c: &Choice, method: &str, parameters: Value, may: bool) -> Answer {
    let Value::Object(parameters) = parameters else { panic!() };
    c.answer(method, &parameters, false, &|| may, &|| {})
}

fn set(c: &Choice, id: &str, may: bool) -> Answer {
    call(c, "SetDefault", json!({"id": id}), may)
}

#[test]
fn what_is_read() {
    let (c, _) = choice("read", TWO, Ok(()));
    let got = reply(call(&c, "Get", json!({}), false))["parameters"].clone();
    assert_eq!(got["default"], "ours");
    assert_eq!(got["seconds"], 5);
    assert_eq!(got["may_set"], false);
    assert_eq!(got["default_is_gone"], false);
    let ids: Vec<_> = got["systems"].as_array().unwrap().iter().map(|s| (s["id"].clone(), s["other_disk"].clone())).collect();
    assert_eq!(ids, [(json!("ours"), json!(false)), (json!("auto-windows"), json!(false)), (json!("auto-windows-1a2b3c4d"), json!(true))]);
    assert_eq!(got["systems"][2]["disk"], "Old Disk");
    assert_eq!(got["systems"][1]["disk"], "");
    let (c, _) = choice("gone", r#"{"windows":[],"default":"auto-windows-1a2b3c4d","seconds":3}"#, Ok(()));
    let got = reply(call(&c, "Get", json!({}), true))["parameters"].clone();
    assert_eq!((got["default"].clone(), got["default_is_gone"].clone()), (json!("ours"), json!(true)));
    assert_eq!(got["systems"].as_array().unwrap().len(), 1);
}

#[test]
fn a_disk_taken_out_leaves_the_list_and_comes_back() {
    let (c, orders) = choice("pulled", r#"{"windows":["auto-windows-1a2b3c4d"],"default":"auto-windows-1a2b3c4d","seconds":5}"#, Ok(()));
    let get = || reply(call(&c, "Get", json!({}), true))["parameters"].clone();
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
    assert_eq!(call(&c, "SetSeconds", json!({"seconds": 3}), false), error("NotAllowed"));
    assert!(orders.lock().unwrap().is_empty());
}

#[test]
fn only_a_word_of_the_list_reaches_the_unit() {
    let (c, orders) = choice("words", TWO, Ok(()));
    for id in ["auto-windows-00000000", "auto-windows-1A2B3C4D", "x", "ours.service", "auto-windows x", "../ours", ""] {
        assert_eq!(set(&c, id, true), error("NotListed"), "{id}");
    }
    for n in [json!(0), json!(61), json!(-1), json!(3.5), json!("3"), json!(null)] {
        assert_eq!(call(&c, "SetSeconds", json!({"seconds": n}), true), error("InvalidParameter"));
    }
    assert_eq!(call(&c, "SetDefault", json!({"id": "ours", "seconds": 3}), true), error("InvalidParameter"));
    assert!(orders.lock().unwrap().is_empty());
    assert_eq!(reply(set(&c, "auto-windows-1a2b3c4d", true))["parameters"], json!({}));
    assert_eq!(reply(call(&c, "SetSeconds", json!({"seconds": 3}), true))["parameters"], json!({}));
    assert_eq!(*orders.lock().unwrap(), ["default-auto-windows-1a2b3c4d", "seconds-3"]);
}

#[test]
fn what_the_unit_says() {
    let (c, _) = choice("disk", TWO, Err(DISK_GONE));
    assert_eq!(set(&c, "auto-windows-1a2b3c4d", true), error("DiskGone"));
    let (c, _) = choice("listed", TWO, Err(NOT_LISTED));
    assert_eq!(set(&c, "auto-windows", true), error("NotListed"));
    // Failed only after what holds was read again, and Failed stays Failed.
    let (c, orders) = choice("failed", r#"{"windows":["auto-windows"],"default":"auto-windows","seconds":5}"#, Err(1));
    assert_eq!(set(&c, "auto-windows", true), error("Failed"));
    assert_eq!(*orders.lock().unwrap(), ["default-auto-windows", "look"]);
}

#[test]
fn what_cannot_be_read_again_is_not_served_as_fresh() {
    let file = std::env::temp_dir().join(format!("rouge-start-choice-stale-{}", std::process::id()));
    std::fs::write(&file, TWO).unwrap();
    let orders = Arc::new(Mutex::new(Vec::new()));
    let heard = orders.clone();
    let run: Run = Box::new(move |order| {
        heard.lock().unwrap().push(order.to_string());
        Err(1)
    });
    let c = Choice::with(file, disks("stale"), run);
    let woken = std::cell::Cell::new(0);
    let Value::Object(three) = json!({"seconds": 3}) else { panic!() };
    assert_eq!(c.answer("SetSeconds", &three, false, &|| true, &|| woken.set(woken.get() + 1)), error("Failed"));
    assert_eq!(woken.get(), 1);
    // The old file is there all the same; and one look, not one for each call.
    for _ in 0..3 {
        assert_eq!(call(&c, "Get", json!({}), true), error("Failed"));
    }
    assert_eq!(*orders.lock().unwrap(), ["seconds-3", "look"]);
}

#[test]
fn a_call_that_orders_nothing_wakes_nobody() {
    let (c, _) = choice("wake", TWO, Ok(()));
    for (method, parameters, may) in [("SetSeconds", json!({"seconds": 3}), false), ("SetDefault", json!({"id": "x"}), true), ("SetX", json!({}), true)] {
        let Value::Object(parameters) = parameters else { panic!() };
        c.answer(method, &parameters, false, &|| may, &|| panic!("woken"));
    }
}

#[test]
fn seconds_need_a_windows_that_is_there() {
    let (c, orders) = choice("absent", r#"{"windows":["auto-windows-ffffffff"],"default":null,"seconds":5}"#, Ok(()));
    assert_eq!(call(&c, "SetSeconds", json!({"seconds": 3}), true), error("NotListed"));
    assert!(orders.lock().unwrap().is_empty());
}

#[test]
fn only_a_program_that_ended_by_itself_has_a_status() {
    assert_eq!(exit_status("ExecMainCode=1\nExecMainStatus=4\n"), 4);
    assert_eq!(exit_status("ExecMainStatus=3\nExecMainCode=2\n"), 1);
    assert_eq!(exit_status("ExecMainCode=0\nExecMainStatus=0\n"), 1);
}
