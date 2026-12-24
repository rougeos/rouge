use super::*;
use std::os::unix::net::UnixStream;

#[test]
fn calls() {
    let call = |s: &str| parse(s.as_bytes());
    assert_eq!(call(r#"{"method":"com.rougeos.MemoryGuard.Watch","more":true}"#), Some(Call::Watch { more: true }));
    assert_eq!(call(r#"{"method":"com.rougeos.MemoryGuard.End","parameters":{"id":7}}"#), Some(Call::End(7)));
    assert_eq!(call(r#"{"method":"com.rougeos.MemoryGuard.Resume","parameters":{}}"#), Some(Call::Resume));
    assert_eq!(call(r#"{"method":"com.rougeos.MemoryGuard.Release","parameters":{"uid":1000}}"#), Some(Call::Release(1000)));
    for bad in ["", "{}", r#"{"method":"Resume"}"#, r#"{"method":"com.rougeos.MemoryGuard.End","parameters":{"id":"7"}}"#] {
        assert_eq!(call(bad), None, "{bad}");
    }
}

#[test]
fn others_are_one_line_without_names() {
    let unit = |uid, id, path: &str, bytes| Unit { uid, id, path: path.into(), bytes };
    let units = [
        unit(1001, 5, "app.slice/app-x-com.their.app-1.scope", 30),
        unit(1000, 6, "app.slice/app-x-com.my.app-1.scope", 10),
        unit(1001, 7, "app.slice/secret.service", 12),
    ];
    let s = state(true, &units, 1000);
    assert_eq!(s["units"].as_array().unwrap().len(), 2);
    assert_eq!(s["units"][0]["app"], "com.my.app");
    assert_eq!(s["units"][1], json!({"id": 0, "app": null, "name": null, "kind": "others", "bytes": 42, "yours": false}));
    let text = s.to_string();
    assert!(!text.contains("their") && !text.contains("secret"));
    assert_eq!(state(false, &[], 1000), json!({"paused": false, "units": []}));
}

fn server() -> (Server, std::path::PathBuf) {
    let path = crate::cgroups::test_dir("server").join("socket");
    (Server::new(UnixListener::bind(&path).unwrap()).unwrap(), path)
}

fn person(_: &UnixStream) -> Option<Who> {
    Some(Who::Person { uid: 1000, session: "1".into() })
}

#[test]
fn two_connections_a_session_and_none_for_a_stranger() {
    let (mut s, path) = server();
    let _all: Vec<UnixStream> = (0..3).map(|_| UnixStream::connect(&path).unwrap()).collect();
    s.serve(Duration::ZERO, person);
    assert_eq!(s.connections.len(), 2);
    let mut stranger = UnixStream::connect(&path).unwrap();
    s.serve(Duration::ZERO, |_| None);
    assert_eq!(s.connections.len(), 2);
    assert_eq!(stranger.read(&mut [0; 1]).unwrap(), 0, "closed");
}

#[test]
fn a_watcher_is_told_at_each_change_and_a_slow_call_is_dropped() {
    let (mut s, path) = server();
    let mut c = UnixStream::connect(&path).unwrap();
    c.write_all(b"{\"method\":\"com.rougeos.MemoryGuard.Watch\",\"more\":true}\0").unwrap();
    assert_eq!(s.serve(Duration::ZERO, person), [(0, Some(Call::Watch { more: true }))]);
    s.publish(false, &[]);
    s.publish(false, &[]);
    s.publish(true, &[]);
    let mut got = [0; 4096];
    let n = c.read(&mut got).unwrap();
    assert_eq!(got[..n].iter().filter(|b| **b == 0).count(), 2);
    let mut slow = UnixStream::connect(&path).unwrap();
    slow.write_all(b"{").unwrap();
    s.serve(Duration::from_secs(1), person);
    s.serve(Duration::from_secs(12), person);
    s.serve(Duration::from_secs(12), person);
    assert_eq!(s.connections.len(), 1);
}
