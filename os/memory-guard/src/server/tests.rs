use super::*;
use std::os::unix::net::UnixStream;

#[test]
fn calls() {
    let call = |s: &str| parse(s.as_bytes());
    assert_eq!(call(r#"{"method":"com.rougeos.MemoryGuard.Watch","more":true}"#), Some(Call::Watch { more: true, asks: false }));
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
        unit(1001, 5, "app.slice/app-x-com.their.app-1.scope", 30 * MIB + 5),
        unit(1000, 6, "app.slice/app-x-com.my.app-1.scope", 10 * MIB + 4095),
        unit(1001, 7, "app.slice/secret.service", 12 * MIB),
    ];
    let s = state(true, &units, 1000, true);
    assert_eq!(s["units"].as_array().unwrap().len(), 2);
    assert_eq!(s["units"][0]["app"], "com.my.app");
    assert_eq!(s["units"][1], json!({"id": 0, "app": null, "name": null, "kind": "others", "bytes": 42 * MIB, "yours": false}));
    assert_eq!(s["units"][0]["bytes"], 10 * MIB);
    let text = s.to_string();
    assert!(!text.contains("their") && !text.contains("secret"));
    assert_eq!(state(false, &[], 1000, true), json!({"paused": false, "units": [], "enough": true}));
}

fn server() -> (Server, std::path::PathBuf) {
    let path = crate::cgroups::test_dir("server").join("socket");
    let accounts = UnixListener::bind(path.with_extension("accounts")).unwrap();
    (Server::new(UnixListener::bind(&path).unwrap(), accounts).unwrap(), path)
}

fn person(_: &UnixStream, _: bool) -> Option<Who> {
    Some(Who::Person { uid: 1000, session: "1".into() })
}

#[test]
fn two_connections_a_session_and_none_for_a_stranger() {
    let (mut s, path) = server();
    let _all: Vec<UnixStream> = (0..3).map(|_| UnixStream::connect(&path).unwrap()).collect();
    s.serve(Duration::ZERO, person);
    assert_eq!(s.connections.len(), 2);
    let mut stranger = UnixStream::connect(&path).unwrap();
    s.serve(Duration::ZERO, |_, _| None);
    assert_eq!(s.connections.len(), 2);
    assert_eq!(stranger.read(&mut [0; 1]).unwrap(), 0, "closed");
}

#[test]
fn a_watcher_is_told_at_each_change_and_a_slow_call_is_dropped() {
    let (mut s, path) = server();
    let mut c = UnixStream::connect(&path).unwrap();
    c.write_all(b"{\"method\":\"com.rougeos.MemoryGuard.Watch\",\"more\":true}\0").unwrap();
    assert_eq!(s.serve(Duration::ZERO, person), [(0, Some(Call::Watch { more: true, asks: false }))]);
    s.publish(false, &[], true, &[]);
    s.publish(false, &[], true, &[]);
    s.publish(true, &[], true, &[]);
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

#[test]
fn a_session_that_closed_a_connection_has_room_for_the_next() {
    let (mut s, path) = server();
    let _watch = UnixStream::connect(&path).unwrap();
    let order = UnixStream::connect(&path).unwrap();
    s.serve(Duration::ZERO, person);
    drop(order);
    let mut next = UnixStream::connect(&path).unwrap();
    next.write_all(b"{\"method\":\"com.rougeos.MemoryGuard.Resume\"}\0").unwrap();
    assert_eq!(s.serve(Duration::ZERO, person).len(), 1);
}

#[test]
fn the_account_service_has_a_socket_of_its_own() {
    let (mut s, path) = server();
    let who = |session: usize| {
        move |_: &UnixStream, accounts: bool| {
            Some(if accounts { Who::Accounts } else { Who::Person { uid: 1000, session: session.to_string() } })
        }
    };
    // Every place of the desktop's socket is taken.
    let mut all = Vec::new();
    for n in 0..MOST {
        all.push(UnixStream::connect(&path).unwrap());
        s.serve(Duration::ZERO, who(n));
    }
    let _one_more = UnixStream::connect(&path).unwrap();
    s.serve(Duration::ZERO, who(MOST));
    assert_eq!(s.connections.len(), MOST);
    // Three sign-outs at once, as at a restart with three people signed in.
    let releases: Vec<UnixStream> = (0..3)
        .map(|n| {
            let mut c = UnixStream::connect(path.with_extension("accounts")).unwrap();
            write!(c, "{{\"method\":\"com.rougeos.MemoryGuard.Release\",\"parameters\":{{\"uid\":{n}}}}}\0").unwrap();
            c
        })
        .collect();
    assert_eq!(s.serve(Duration::ZERO, who(0)).len(), 3);
    assert_eq!(s.connections.len(), MOST + releases.len());
}

#[test]
fn a_caller_without_end_shuts_the_desktops_socket_for_a_moment() {
    let ms = Duration::from_millis;
    let (mut s, path) = server();
    let listened = |s: &Server, at| {
        let mut fds = Vec::new();
        s.poll_fds(at, &mut fds);
        fds.len() - s.connections.len()
    };
    let who = |_: &UnixStream, accounts: bool| accounts.then_some(Who::Accounts);
    let _many: Vec<UnixStream> = (0..TOO_MANY + 1).map(|_| UnixStream::connect(&path).unwrap()).collect();
    assert_eq!((listened(&s, ms(0)), s.shut_for(ms(0))), (2, None));
    s.serve(ms(1000), who);
    assert_eq!(s.refused, TOO_MANY as u64 + 1);
    assert_eq!((listened(&s, ms(1010)), s.shut_for(ms(1010))), (1, Some(ms(40))));
    // One that comes now waits where it is; the account service is let in.
    let _waits = UnixStream::connect(&path).unwrap();
    let _release = UnixStream::connect(path.with_extension("accounts")).unwrap();
    s.serve(ms(1010), who);
    assert_eq!((s.refused, s.connections.len()), (TOO_MANY as u64 + 1, 1));
    assert_eq!((listened(&s, ms(1050)), s.shut_for(ms(1050))), (2, None));
    s.serve(ms(1050), who);
    assert_eq!(s.refused, TOO_MANY as u64 + 2);
    // Fewer than that many shut nothing.
    assert_eq!(s.shut_for(ms(1050)), None);
}

#[test]
fn a_caller_behind_many_is_taken_in_the_same_go() {
    let (mut s, path) = server();
    let _many: Vec<UnixStream> = (0..40).map(|_| UnixStream::connect(&path).unwrap()).collect();
    let _desktop = UnixStream::connect(&path).unwrap();
    let asked = std::cell::Cell::new(0);
    s.serve(Duration::ZERO, |stream, accounts| {
        asked.set(asked.get() + 1);
        (asked.get() > 40).then(|| person(stream, accounts)).flatten()
    });
    assert_eq!((s.refused, s.connections.len()), (40, 1));
}

#[test]
fn a_person_who_signs_out_has_no_connection_left() {
    let (mut s, path) = server();
    let _desktop = UnixStream::connect(&path).unwrap();
    s.serve(Duration::ZERO, person);
    let id = s.connections[0].id;
    s.close(1001);
    s.serve(Duration::ZERO, person);
    assert_eq!(s.connections.iter().map(|c| c.id).collect::<Vec<_>>(), [id]);
    s.close(1000);
    s.serve(Duration::ZERO, person);
    assert!(s.connections.is_empty());
}

#[test]
fn a_watcher_is_one_whose_desktop_can_be_asked() {
    let (mut s, path) = server();
    let mut watch = UnixStream::connect(&path).unwrap();
    let _order = UnixStream::connect(&path).unwrap();
    s.serve(Duration::ZERO, person);
    assert!(s.watchers().is_empty());
    watch.write_all(b"{\"method\":\"com.rougeos.MemoryGuard.Watch\",\"more\":true}\0").unwrap();
    s.serve(Duration::ZERO, person);
    assert_eq!(s.watchers(), [1000]);
    drop(watch);
    s.serve(Duration::ZERO, person);
    assert!(s.watchers().is_empty());
}

#[test]
fn a_watcher_that_does_not_read_is_left_one_word_and_then_told_the_newest() {
    let (mut s, path) = server();
    let mut c = UnixStream::connect(&path).unwrap();
    c.write_all(b"{\"method\":\"com.rougeos.MemoryGuard.Watch\",\"more\":true}\0").unwrap();
    s.serve(Duration::ZERO, person);
    let units: Vec<Unit> = (1..=512).map(|i| Unit { uid: 1000, id: i, path: format!("app.slice/{i}.scope"), bytes: MIB }).collect();
    for n in 1..=200 {
        s.publish(true, &units[..n], true, &[]);
    }
    assert_eq!(s.connections.len(), 1, "not closed for what it has not read");
    assert!(s.connections[0].output.len() < 64 * 1024);
    c.set_nonblocking(true).unwrap();
    let (mut got, mut buf) = (Vec::new(), [0; 1 << 16]);
    for _ in 0..1000 {
        while let Ok(n @ 1..) = c.read(&mut buf) {
            got.extend_from_slice(&buf[..n]);
        }
        s.serve(Duration::ZERO, person);
        s.publish(true, &units[..200], true, &[]);
    }
    let last = got.split(|b| *b == 0).rfind(|m| !m.is_empty()).unwrap();
    let last: Value = serde_json::from_slice(last).unwrap();
    assert_eq!(last["parameters"]["units"].as_array().unwrap().len(), 200);
}

const TAKES_PART: &[u8] = b"{\"method\":\"com.rougeos.MemoryGuard.Watch\",\"more\":true,\"parameters\":{\"asks\":true}}\0";
const ASKED_CALL: &[u8] = b"{\"method\":\"com.rougeos.MemoryGuard.Asked\",\"oneway\":true}\0";

fn told(watch: &mut UnixStream) -> Value {
    let mut got = [0; 4096];
    let n = watch.read(&mut got).unwrap();
    serde_json::from_slice(&got[..n - 1]).unwrap()
}

#[test]
fn only_a_desktop_that_takes_part_is_told_that_memory_is_short_once() {
    let (mut s, path) = server();
    let mut takes = UnixStream::connect(&path).unwrap();
    let mut plain = UnixStream::connect(&path).unwrap();
    takes.write_all(TAKES_PART).unwrap();
    plain.write_all(b"{\"method\":\"com.rougeos.MemoryGuard.Watch\",\"more\":true}\0").unwrap();
    s.serve(Duration::ZERO, person);
    let id = s.taking_part();
    assert_eq!(id.len(), 1);
    s.publish(false, &[], true, &[]);
    assert_eq!(told(&mut takes)["parameters"]["short"], false);
    assert!(told(&mut plain)["parameters"].get("short").is_none());
    s.publish(false, &[], true, &id);
    assert_eq!(told(&mut takes)["parameters"]["short"], true);
    plain.set_nonblocking(true).unwrap();
    assert!(plain.read(&mut [0; 64]).is_err(), "nothing new for it");
    takes.set_nonblocking(true).unwrap();
    s.publish(false, &[], true, &id);
    assert!(takes.read(&mut [0; 64]).is_err(), "not said again");
}

#[test]
fn a_watching_connection_may_say_asked_a_few_times_a_second_and_nothing_else() {
    let (mut s, path) = server();
    let mut watch = UnixStream::connect(&path).unwrap();
    watch.write_all(TAKES_PART).unwrap();
    s.serve(Duration::ZERO, person);
    let id = s.taking_part();
    for second in [1, 3] {
        for _ in 0..4 {
            watch.write_all(ASKED_CALL).unwrap();
            assert!(s.serve(Duration::from_secs(second), person).is_empty(), "nothing to answer");
        }
        assert_eq!(s.take_asked(), id);
        assert!(s.take_asked().is_empty());
    }
    watch.write_all(ASKED_CALL).unwrap();
    s.serve(Duration::from_secs(3), person);
    assert!(s.taking_part().is_empty(), "too many in a second");

    let (mut s, path) = server();
    let mut watch = UnixStream::connect(&path).unwrap();
    watch.write_all(TAKES_PART).unwrap();
    s.serve(Duration::ZERO, person);
    watch.write_all(b"{\"method\":\"com.rougeos.MemoryGuard.Resume\"}\0").unwrap();
    s.serve(Duration::ZERO, person);
    assert!(s.watchers().is_empty());
}

#[test]
fn asked_from_a_desktop_that_does_not_take_part_closes_it() {
    let (mut s, path) = server();
    let mut watch = UnixStream::connect(&path).unwrap();
    watch.write_all(b"{\"method\":\"com.rougeos.MemoryGuard.Watch\",\"more\":true}\0").unwrap();
    s.serve(Duration::ZERO, person);
    watch.write_all(ASKED_CALL).unwrap();
    s.serve(Duration::ZERO, person);
    assert!(s.take_asked().is_empty() && s.watchers().is_empty());
}

#[test]
fn a_desktop_hears_with_nothing_unread_and_no_short_still_said() {
    let (mut s, path) = server();
    let mut watch = UnixStream::connect(&path).unwrap();
    watch.write_all(TAKES_PART).unwrap();
    s.serve(Duration::ZERO, person);
    let id = s.taking_part();
    assert_eq!(s.hearing(), id, "before its first word");
    s.publish(false, &[], true, &id);
    assert!(s.hearing().is_empty() && s.taking_part() == id, "its last word says short");
    told(&mut watch);
    s.publish(false, &[], true, &[]);
    assert_eq!(s.hearing(), id);
    s.connections[0].output.push(b'{');
    assert!(s.hearing().is_empty() && s.taking_part() == id, "something unread");
}

#[test]
fn a_connection_that_is_closed_is_told_nothing_more() {
    let (mut s, path) = server();
    let mut watch = UnixStream::connect(&path).unwrap();
    watch.write_all(TAKES_PART).unwrap();
    s.serve(Duration::ZERO, person);
    s.close(1000);
    s.publish(false, &[], true, &[]);
    watch.set_nonblocking(true).unwrap();
    assert!(watch.read(&mut [0; 64]).is_err());
}

#[test]
fn only_a_persons_connection_watches_and_takes_part() {
    let (mut s, path) = server();
    let mut accounts = UnixStream::connect(path.with_extension("accounts")).unwrap();
    accounts.write_all(TAKES_PART).unwrap();
    s.serve(Duration::ZERO, |_, _| Some(Who::Accounts));
    assert!(s.taking_part().is_empty() && s.hearing().is_empty());
}
