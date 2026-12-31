use super::*;

/// A machine at sign-in (or in a person's session), and a clock that the test moves.
struct Walk {
    machine: Machine,
    began: Instant,
    now: Instant,
}

impl Walk {
    fn new(is_nobodys: bool) -> Self {
        Walk::at_place(if is_nobodys { Place::Screen } else { Place::Person })
    }

    fn at_place(place: Place) -> Self {
        let began = Instant::now();
        Walk { machine: Machine::new(place, began), began, now: began }
    }

    fn at(&mut self, millis: u64) -> Vec<Act> {
        self.now = self.began + Duration::from_millis(millis);
        self.machine.step(Input::Tick, self.now)
    }

    fn order(&mut self, said: Option<&str>, is_on: bool, leaves: bool) -> Vec<Act> {
        let said = said.map(|text| Said { text: text.into(), lang: "en".into(), is_low: false });
        let order = Order { number: 0, said, leaves, is_on, changed: false, was_on: is_on, at: self.now };
        self.machine.step(Input::Order { order, unsent: false }, self.now)
    }

    fn say(&mut self, text: &str) -> Vec<Act> {
        self.order(Some(text), true, false)
    }

    fn step(&mut self, input: Input) -> Vec<Act> {
        self.machine.step(input, self.now)
    }

    fn reply(&mut self, code: u16) -> Vec<Act> {
        self.step(Input::Reply { code, unsent: 0 })
    }

    /// Connected and named, the replies given up to, and not including, the one to `last`.
    fn up_to(&mut self, text: &str, is_on: bool, last: u16) {
        self.order(Some(text), is_on, false);
        self.step(Input::Connected);
        for code in [208, 213, 201, 230, 225].iter().take_while(|code| **code != last) {
            self.reply(*code);
        }
    }
}

fn line(text: &str) -> Act {
    Act::Send { bytes: format!("{text}\r\n").into_bytes(), text_of: None }
}

fn text(text: &str) -> Act {
    Act::Send { bytes: format!("{text}\r\n.\r\n").into_bytes(), text_of: Some(0) }
}

#[test]
fn a_sentence_goes_request_by_request() {
    let mut walk = Walk::new(false);
    assert_eq!(walk.say("one"), [Act::Socket, Act::Connect]);
    assert_eq!(walk.step(Input::Connected), [line("SET self CLIENT_NAME rouge:screen:main")]);
    assert_eq!(walk.reply(208), [line("CANCEL self")]);
    assert_eq!(walk.reply(213), [line("SET self LANGUAGE en")]);
    assert_eq!(walk.reply(201), [line("SPEAK")]);
    assert_eq!(walk.reply(230), [text("one")]);
    assert_eq!(walk.reply(225), [Act::Heard]);
    assert_eq!(walk.machine.wake(), None);
    assert_eq!(walk.say("two"), [line("CANCEL self")]);
    assert_eq!(walk.reply(213), [line("SET self LANGUAGE en")]);
}

/// Whatever comes while `SPEAK` waits for its answer, the old sentence's text never leaves.
#[test]
fn what_no_longer_counts_never_leaves() {
    let newer: [(Option<&str>, bool, bool); 4] = [(None, true, true), (Some("newer"), true, false), (None, true, false), (Some("off"), false, false)];
    for (said, is_on, leaves) in newer {
        let mut walk = Walk::new(false);
        walk.up_to("old", true, 230);
        let mut acts = walk.order(said, is_on, leaves);
        assert!(acts.contains(&Act::Drop), "{said:?}: {acts:?}");
        acts.extend(walk.reply(230));
        assert!(!acts.contains(&text("old")), "{said:?}: {acts:?}");
    }
    // And with its text on the way to being written: the connection goes.
    let mut walk = Walk::new(false);
    walk.up_to("old", true, 225);
    let order = Order { number: 0, said: None, leaves: false, is_on: true, changed: false, was_on: true, at: walk.now };
    assert_eq!(walk.step(Input::Order { order, unsent: true }), [Act::Drop]);
}

#[test]
fn what_was_sent_is_cancelled_where_it_is() {
    // Waiting for the text's answer, and after it.
    for last in [225, 0] {
        let mut walk = Walk::new(false);
        walk.up_to("one", true, last);
        assert_eq!(walk.order(None, true, false), [line("CANCEL self")]);
        if last == 225 {
            assert_eq!(walk.reply(225), []);
        }
        assert_eq!(walk.reply(213), []);
    }
    // The farewell, on its own connection.
    let mut walk = Walk::new(false);
    walk.up_to("off", false, 0);
    assert_eq!(walk.order(None, false, false), [line("CANCEL self"), Act::Drop]);
    // A refusal ends the connection, and is said.
    let mut walk = Walk::new(false);
    walk.up_to("one", true, 0);
    walk.order(None, true, false);
    assert_eq!(walk.reply(514), [Act::Drop, Act::Failed(ErrorKind::InvalidData)]);
}

#[test]
fn the_screen_left_is_not_spoken_to_again() {
    let mut walk = Walk::new(false);
    walk.up_to("one", true, 0);
    let at = walk.now;
    let leaves = Order { number: 0, said: None, leaves: true, is_on: true, changed: false, was_on: true, at };
    let said = Order { number: 0, said: Some(Said { text: "two".into(), lang: "en".into(), is_low: false }), leaves: false, is_on: true, changed: false, was_on: true, at };
    // Both before the thread took either.
    let acts = walk.step(Input::Order { order: said.after(leaves), unsent: false });
    assert_eq!(acts, [line("CANCEL self"), Act::Drop, Act::Socket, Act::Connect]);
}

#[test]
fn sent_again_only_where_it_was_certainly_not_taken() {
    // A connection from before fails before the text left.
    let mut walk = Walk::new(false);
    walk.up_to("one", true, 0);
    walk.say("two");
    assert_eq!(walk.step(Input::Broken(ErrorKind::UnexpectedEof)), [Act::Drop, Act::Socket, Act::Connect]);
    // And only once.
    walk.step(Input::Connected);
    assert_eq!(walk.step(Input::Broken(ErrorKind::UnexpectedEof)), [Act::Drop, Act::Failed(ErrorKind::UnexpectedEof)]);
    // After the text left it is not.
    let mut walk = Walk::new(false);
    walk.up_to("one", true, 0);
    walk.say("two");
    for code in [213, 201, 230] {
        walk.reply(code);
    }
    assert_eq!(walk.step(Input::Broken(ErrorKind::UnexpectedEof)), [line("CANCEL self"), Act::Drop, Act::Failed(ErrorKind::UnexpectedEof)]);
    // A new one is not tried twice either.
    let mut walk = Walk::new(false);
    walk.up_to("one", true, 201);
    assert_eq!(walk.step(Input::Broken(ErrorKind::UnexpectedEof)), [Act::Drop, Act::Failed(ErrorKind::UnexpectedEof)]);
}

#[test]
fn every_limit_counts_from_the_order() {
    let mut walk = Walk::new(false);
    // Taken late: what is left of its second.
    let order = Order { number: 0, said: Some(Said { text: "one".into(), lang: "en".into(), is_low: false }), leaves: false, is_on: true, changed: false, was_on: true, at: walk.now };
    walk.at(600);
    walk.step(Input::Order { order: order.clone(), unsent: false });
    assert_eq!(walk.machine.wake(), Some(walk.began + LIMIT));
    assert_eq!(walk.at(999), []);
    assert_eq!(walk.at(1000), [Act::Drop, Act::Failed(ErrorKind::TimedOut)]);
    // Taken after it: nothing is sent.
    assert_eq!(walk.step(Input::Order { order, unsent: false }), [Act::Failed(ErrorKind::TimedOut)]);
}

#[test]
fn a_voice_that_was_just_started_has_longer() {
    let mut walk = Walk::new(true);
    walk.say("one");
    assert_eq!(walk.machine.wake(), Some(walk.began + COLD));
    assert_eq!(walk.at(1900), []);
    // A newer order ends the wait, and has as long while nothing has answered.
    assert_eq!(walk.say("two"), [Act::Drop, Act::Connect]);
    assert_eq!(walk.machine.wake(), Some(walk.now + COLD));
    walk.step(Input::Connected);
    for code in [208, 213, 201, 230, 225] {
        walk.reply(code);
    }
    // It has answered: a second from here on.
    walk.say("three");
    assert_eq!(walk.machine.wake(), Some(walk.now + LIMIT));
    // A person's session starts nothing and waits a second.
    let mut walk = Walk::new(false);
    walk.say("one");
    assert_eq!(walk.machine.wake(), Some(walk.began + LIMIT));
}

#[test]
fn off_the_target_and_the_connection_go_after_ten_seconds() {
    let off = |walk: &mut Walk| {
        let said = Some(Said { text: "off".into(), lang: "en".into(), is_low: false });
        let order = Order { number: 0, said, leaves: false, is_on: false, changed: true, was_on: true, at: walk.now };
        walk.step(Input::Order { order, unsent: false })
    };
    // (As the reader itself turns on.)
    let on = |walk: &mut Walk| {
        let said = Some(Said { text: "on".into(), lang: "en".into(), is_low: false });
        let order = Order { number: 0, said, leaves: false, is_on: true, changed: true, was_on: false, at: walk.now };
        walk.step(Input::Order { order, unsent: false })
    };
    let answered = |walk: &mut Walk| {
        walk.step(Input::Connected);
        for code in [208, 213, 201, 230, 225] {
            walk.reply(code);
        }
    };
    let mut walk = Walk::new(true);
    on(&mut walk);
    answered(&mut walk);
    // (A change of the reader is told on, though the target stays wanted.)
    assert_eq!(off(&mut walk)[0], Act::Target(true));
    for code in [213, 201, 230, 225] {
        walk.reply(code);
    }
    assert_eq!(walk.machine.wake(), Some(walk.began + GRACE));
    assert_eq!(walk.at(9999), []);
    assert_eq!(walk.at(10000), [Act::Target(false), Act::Drop]);
    // And not where it is on again by then.
    let mut walk = Walk::new(true);
    on(&mut walk);
    answered(&mut walk);
    off(&mut walk);
    assert_eq!(on(&mut walk)[0], Act::Target(true));
    for code in [213, 201, 230, 225] {
        walk.reply(code);
    }
    // Neither the target nor the connection goes then.
    assert_eq!(walk.at(20000), []);
    // The farewell is cancelled like any sentence, on its connection, and that is the last on it.
    let mut walk = Walk::new(false);
    walk.up_to("on", true, 0);
    off(&mut walk);
    for code in [213, 201, 230, 225] {
        walk.reply(code);
    }
    assert_eq!(walk.order(None, false, false), [line("CANCEL self"), Act::Drop]);
}

#[test]
fn in_a_setup_the_target_stays_once_it_was_started() {
    let mut walk = Walk::new(true);
    walk.machine.keeps_target = true;
    walk.up_to("on", true, 0);
    let order = Order { number: 0, said: None, leaves: false, is_on: false, changed: true, was_on: true, at: walk.now };
    walk.step(Input::Order { order, unsent: false });
    let acts = walk.at(20000);
    assert!(!acts.contains(&Act::Target(false)), "{acts:?}");
}

#[test]
fn the_target_is_wanted_where_nobody_is_signed_in() {
    let mut walk = Walk::new(true);
    assert_eq!(walk.say("on")[0], Act::Target(true));
    // A person's session asks for none.
    let mut walk = Walk::new(false);
    assert!(!walk.say("on").iter().any(|act| matches!(act, Act::Target(_))));
}

#[test]
fn only_a_reply_of_the_protocol_is_read() {
    let is = |a: &str| reply(a.as_bytes());
    assert_eq!(is("230 OK RECEIVING DATA\r\n"), Ok(Some((230, 23))));
    assert_eq!(is("225-21\r\n225 OK\r\nmore"), Ok(Some((225, 16))));
    assert_eq!(is("702-21\r\n702-3\r\n702 END\r\n"), Ok(Some((702, 24))));
    for part in ["", "230 OK", "230 OK\r", "702 ", "225-21\r\n"] {
        assert_eq!(is(part), Ok(None), "{part:?}");
    }
    for nonsense in ["\r\n", "hello\r\n", "20 OK\r\n", "230 OK\n", "2300 OK\r\n", "225-1\r\n226 OK\r\n"] {
        assert_eq!(is(nonsense), Err(()), "{nonsense:?}");
    }
}

/// On and off before the thread took either: nothing is tried, nothing is asked for, nothing fails.
#[test]
fn on_and_off_at_once_is_nothing() {
    let at = Instant::now();
    let said = |text: &str| Some(Said { text: text.into(), lang: "en".into(), is_low: false });
    let change = |is_on: bool, text: &str| Order { number: 0, said: said(text), leaves: false, is_on, changed: true, was_on: !is_on, at };
    let both = change(false, "off").after(change(true, "on"));
    assert_eq!(both.said, None);
    let mut walk = Walk::new(true);
    assert_eq!(walk.step(Input::Order { order: both, unsent: false }), [Act::Target(false)]);
    // Off, on and off: the reader was on, and takes its leave.
    let all = change(false, "off").after(change(true, "on").after(change(false, "off")));
    assert_eq!(all.said, said("off"));
}

/// An event is no answer, wherever it comes.
#[test]
fn an_event_is_no_answer() {
    let mut walk = Walk::new(false);
    walk.up_to("one", true, 230);
    assert_eq!(walk.reply(703), []);
    assert_eq!(walk.reply(230), [text("one")]);
    assert_eq!(walk.reply(702), []);
    assert_eq!(walk.reply(225), [Act::Heard]);
    // With nothing asked, what comes by itself ends the connection, and is no failure.
    assert_eq!(walk.reply(702), [Act::Drop]);
}

/// However long it tries to connect, the socket's unit is ordered once for a sentence.
#[test]
fn the_socket_unit_is_asked_for_once_a_sentence() {
    let mut walk = Walk::new(false);
    let mut acts = walk.say("one");
    for n in 1..60 {
        walk.step(Input::NotConnected(ErrorKind::NotFound));
        acts.extend(walk.at(n * 20));
    }
    assert_eq!(acts.iter().filter(|act| **act == Act::Socket).count(), 1);
    assert!(acts.iter().filter(|act| **act == Act::Connect).count() > 40);
    // And none where nobody is signed in: the target has it.
    assert!(!Walk::new(true).say("one").contains(&Act::Socket));
}

/// On the installer's stick a connection starts the voice: every new one has the long limit until it answers,
/// and nothing is ordered of any service manager.
#[test]
fn the_stick_orders_nothing_and_waits_for_each_new_connection() {
    // An order that is taken late still has its five seconds.
    let mut walk = Walk::at_place(Place::Stick);
    let said = Some(Said { text: "one".into(), lang: "en".into(), is_low: false });
    let order = Order { number: 0, said, leaves: false, is_on: true, changed: false, was_on: true, at: walk.began };
    walk.at(1500);
    assert_eq!(walk.step(Input::Order { order, unsent: false }), [Act::Connect]);
    let mut walk = Walk::at_place(Place::Stick);
    let mut acts = walk.say("one");
    assert_eq!(acts, [Act::Connect]);
    assert_eq!(walk.machine.wake(), Some(walk.began + COLD));
    acts.extend(walk.at(1500));
    acts.extend(walk.step(Input::Connected));
    // A newer order, on a connection that has not answered.
    acts.extend(walk.say("two"));
    assert_eq!(walk.machine.wake(), Some(walk.now + COLD));
    acts.extend(walk.step(Input::Connected));
    for code in [208, 213, 201, 230, 225] {
        acts.extend(walk.reply(code));
    }
    acts.extend(walk.say("three"));
    assert_eq!(walk.machine.wake(), Some(walk.now + LIMIT));
    // The connection lost: the new one may have to start the voice again.
    acts.extend(walk.step(Input::Broken(ErrorKind::UnexpectedEof)));
    assert_eq!(walk.machine.wake(), Some(walk.now + COLD));
    assert!(!acts.iter().any(|act| matches!(act, Act::Target(_) | Act::Socket)));
}

/// A sentence that left and has no answer in time may be playing: `CANCEL` goes before its connection does.
#[test]
fn a_text_without_an_answer_is_cancelled_before_the_connection_goes() {
    let mut walk = Walk::new(false);
    walk.up_to("one", true, 225);
    let failed = Act::Failed(ErrorKind::TimedOut);
    assert_eq!(walk.at(1000), [line("CANCEL self"), Act::Drop, failed]);
    // And not where no text left.
    let mut walk = Walk::new(false);
    walk.up_to("one", true, 230);
    assert_eq!(walk.at(1000), [Act::Drop, Act::Failed(ErrorKind::TimedOut)]);
}

/// An answer to a request that has not wholly left is none: the connection goes, as at a wrong code.
#[test]
fn a_request_that_has_not_left_has_no_answer() {
    let mut walk = Walk::new(false);
    walk.up_to("one", true, 225);
    let failed = Act::Failed(ErrorKind::InvalidData);
    assert_eq!(walk.step(Input::Reply { code: 225, unsent: 1 }), [line("CANCEL self"), Act::Drop, failed]);
    // With a later request still waiting, the earlier one is answered.
    let mut walk = Walk::new(false);
    walk.up_to("one", true, 225);
    walk.order(None, true, false);
    assert_eq!(walk.step(Input::Reply { code: 225, unsent: 1 }), []);
}

/// Where nobody is signed in, a sentence said and heard on a connection that stands.
fn standing(walk: &mut Walk) {
    walk.say("one");
    walk.step(Input::Connected);
    for code in [208, 213, 201, 230, 225] {
        walk.reply(code);
    }
}

fn closed() -> Input {
    Input::Broken(ErrorKind::UnexpectedEof)
}

fn count(acts: &[Act], wanted: &Act) -> usize {
    acts.iter().filter(|act| *act == wanted).count()
}

#[test]
fn an_idle_connection_that_is_closed_asks_for_the_target_once() {
    let mut walk = Walk::new(true);
    standing(&mut walk);
    assert_eq!(walk.step(closed()), [Act::Drop, Act::Again]);
    // No connection until there is a sentence, which has as long as a cold voice takes.
    assert_eq!((walk.at(20000), walk.machine.wake()), (vec![], None));
    assert_eq!(walk.say("two"), [Act::Connect]);
    assert_eq!(walk.machine.wake(), Some(walk.now + COLD));
    // Not where we end it, for what came or was not answered.
    let mut walk = Walk::new(true);
    standing(&mut walk);
    assert_eq!(walk.step(Input::Broken(ErrorKind::InvalidData)), [Act::Drop]);
    // Nor in a person's session, nor on the stick.
    for place in [Place::Person, Place::Stick] {
        let mut walk = Walk::at_place(place);
        standing(&mut walk);
        assert_eq!(walk.step(closed()), [Act::Drop], "{place:?}");
    }
}

#[test]
fn a_sentence_whose_connection_is_closed_asks_once_and_is_tried_again() {
    // A connection from before, and a new one.
    for is_new in [false, true] {
        let mut walk = Walk::new(true);
        standing(&mut walk);
        walk.at(2000);
        let mut acts = walk.say("two");
        if is_new {
            walk.step(closed());
            walk.step(Input::Connected);
            for code in [208, 213, 201, 230, 225] {
                walk.reply(code);
            }
            walk.step(closed());
            acts = walk.say("two");
            walk.step(Input::Connected);
        }
        assert!(!acts.contains(&Act::Again), "{is_new}: {acts:?}");
        assert_eq!(walk.step(closed()), [Act::Drop, Act::Again, Act::Connect], "{is_new}");
        assert_eq!(walk.machine.wake(), Some(walk.now + COLD), "{is_new}");
        // The voice dies at each start: no second order, and the sentence is given up.
        walk.step(Input::Connected);
        assert_eq!(walk.step(closed()), [Act::Drop, Act::Failed(ErrorKind::UnexpectedEof)], "{is_new}");
        assert_eq!(walk.at(30000), [], "{is_new}");
    }
}

#[test]
fn a_text_that_left_is_not_sent_again_and_the_target_is_asked_for() {
    let mut walk = Walk::new(true);
    standing(&mut walk);
    walk.say("two");
    for code in [213, 201, 230] {
        walk.reply(code);
    }
    let failed = Act::Failed(ErrorKind::UnexpectedEof);
    assert_eq!(walk.step(closed()), [line("CANCEL self"), Act::Drop, Act::Again, failed]);
}

#[test]
fn nobody_at_the_socket_asks_for_the_target_once_a_sentence() {
    let mut walk = Walk::new(true);
    standing(&mut walk);
    walk.step(Input::Broken(ErrorKind::InvalidData));
    let at = walk.now;
    let mut acts = walk.say("two");
    for n in 1..300 {
        acts.extend(walk.step(Input::NotConnected(ErrorKind::ConnectionRefused)));
        acts.extend(walk.at(n * 20));
    }
    assert_eq!((count(&acts, &Act::Again), count(&acts, &Act::Failed(ErrorKind::ConnectionRefused))), (1, 1), "{acts:?}");
    assert!(walk.now - at > COLD && count(&acts, &Act::Connect) > 200, "it had its five seconds");
    // The order that started the target was the first sentence's.
    let mut walk = Walk::new(true);
    walk.say("one");
    assert!(!walk.step(Input::NotConnected(ErrorKind::NotFound)).contains(&Act::Again));
    // A line that is full is somebody.
    let mut walk = Walk::new(true);
    standing(&mut walk);
    walk.step(Input::Broken(ErrorKind::InvalidData));
    walk.say("two");
    assert_eq!(walk.step(Input::NotConnected(ErrorKind::WouldBlock)), []);
}

#[test]
fn with_the_reader_off_the_target_is_not_asked_for() {
    let mut walk = Walk::new(true);
    standing(&mut walk);
    let said = Some(Said { text: "off".into(), lang: "en".into(), is_low: false });
    walk.step(Input::Order { order: Order { number: 0, said, leaves: false, is_on: false, changed: true, was_on: true, at: walk.now }, unsent: false });
    for code in [213, 201, 230, 225] {
        walk.reply(code);
    }
    assert_eq!(walk.step(closed()), [Act::Drop]);
}

#[test]
fn on_the_stick_a_new_connection_that_is_closed_is_tried_once_more() {
    let mut walk = Walk::at_place(Place::Stick);
    walk.say("one");
    walk.step(Input::Connected);
    assert_eq!(walk.step(closed()), [Act::Drop, Act::Connect]);
    walk.step(Input::Connected);
    assert_eq!(walk.step(closed()), [Act::Drop, Act::Failed(ErrorKind::UnexpectedEof)]);
    // Not after what is no reply, and not once its text left.
    let mut walk = Walk::at_place(Place::Stick);
    walk.up_to("one", true, 201);
    assert_eq!(walk.step(Input::Broken(ErrorKind::InvalidData)), [Act::Drop, Act::Failed(ErrorKind::InvalidData)]);
    let mut walk = Walk::at_place(Place::Stick);
    walk.up_to("one", true, 225);
    assert_eq!(walk.step(closed()), [line("CANCEL self"), Act::Drop, Act::Failed(ErrorKind::UnexpectedEof)]);
}

/// A sentence of the lowest priority says so before its language, and the next one takes it back.
#[test]
fn the_lowest_priority_is_asked_for_and_taken_back() {
    let mut walk = Walk::new(true);
    let said = |text: &str, is_low| Some(Said { text: text.into(), lang: "en".into(), is_low });
    let order = |said, at| Order { number: 0, said, leaves: false, is_on: true, changed: false, was_on: true, at };
    walk.step(Input::Order { order: order(said("60", true), walk.now), unsent: false });
    walk.step(Input::Connected);
    walk.reply(208);
    assert_eq!(walk.reply(213), [line("SET self PRIORITY notification")]);
    assert_eq!(walk.reply(202), [line("SET self LANGUAGE en")]);
    for code in [201, 230, 225] {
        walk.reply(code);
    }
    // The same again: it stands on the connection.
    walk.step(Input::Order { order: order(said("65", true), walk.now), unsent: false });
    assert_eq!(walk.reply(213), [line("SET self LANGUAGE en")]);
    for code in [201, 230, 225] {
        walk.reply(code);
    }
    walk.step(Input::Order { order: order(said("on", false), walk.now), unsent: false });
    assert_eq!(walk.reply(213), [line("SET self PRIORITY text")]);
    assert_eq!(walk.reply(202), [line("SET self LANGUAGE en")]);
}
