#![cfg(target_os = "linux")]
use super::*;

fn short(address: &str) -> String {
    let mut address = address.to_string();
    shorten(&mut address);
    address
}

#[test]
fn an_address_is_told_whole_or_as_whose_it_is() {
    let x = |n: usize| "x".repeat(n);
    let whole = format!("https://a.example/{}", x(ADDRESS - 18));
    assert_eq!(short(&whole), whole);
    // Quotes take two bytes on the line, so half as many are too many for a message.
    assert_eq!(short(&format!("data:,{}", "\"".repeat(ADDRESS / 2))), "data:");
    let long = x(ADDRESS + 1);
    for (address, whose) in [
        (format!("https://a.example/{long}"), "https://a.example/"),
        (format!("https://a.example?{long}"), "https://a.example/"),
        (format!("https://a.example:8443#{long}"), "https://a.example:8443/"),
        (format!("https://bank.example@a.example/{long}"), "https://a.example/"),
        (format!("https://{long}@a.example/"), "https://a.example/"),
        (format!("https://{long}/"), "https:"),
        (format!("file:///{long}"), "file:"),
        (format!("data:text/html,//b.example/{long}"), "data:"),
        (format!("{long}:"), ""),
        (long.clone(), ""),
    ] {
        assert_eq!(short(&address), whose);
    }
}

#[test]
fn what_does_not_fit_is_made_to_or_left_out() {
    let name = |name: &str| match fit(ToApp::Download { page: 1, download: 1, address: String::new(), name: name.into() }) {
        Some(ToApp::Download { name, .. }) => name,
        _ => panic!("{name:?} was left out"),
    };
    for (asked, told) in [("a.txt", "a.txt"), ("/etc/a", "_etc_a"), ("a\0b\n", "a_b_"), ("..", "_"), (".", "_"), ("", "_"), ("/", "_"), ("...", "...")] {
        assert_eq!(name(asked), told);
    }
    // Two bytes each: no half of one is left.
    assert_eq!(name(&format!("a{}", "é".repeat(WORDS))).len(), WORDS - 1);
    let caret = |place: [f32; 4]| fit(ToApp::Caret { page: 1, place: Some(place) });
    assert!(caret([1.0, 1.0, 0.0, 9.0]).is_some() && caret([0.0, 0.0, -1.0, 0.0]).is_none() && caret([f32::INFINITY, 0.0, 0.0, 0.0]).is_none());
    let asks = |origin: String| ToApp::Question { page: 1, question: 1, asks: crate::line::message::Asks::Permission { wants: vec![], origin, top: String::new() } };
    assert!(fit(asks("https://a.example".into())).is_some());
    assert!(fit(asks(format!("https://{}.a.example", "x".repeat(WORDS)))).is_none(), "a part of who asks is somebody else");
}

#[test]
fn a_page_lends_no_more_than_is_taken() {
    let mut lender = Lender::default();
    assert_eq!(lender.lend(Layer::Popup, (POPUP + 1, 1)), None, "a list larger than the app takes is not shown");
    assert_eq!(lender.lend(Layer::Popup, (1, POPUP)), Some(1));
    for n in 2..2 + LENT as u64 {
        assert_eq!(lender.lend(Layer::Main, (9000, 9000)), Some(n), "a page is as large as the app made it");
    }
    assert_eq!(lender.lend(Layer::Main, (1, 1)), None);
    assert_eq!(lender.done(2), Some(Layer::Main), "it changed meanwhile");
    assert_eq!((lender.done(2), lender.done(3)), (None, None));
}
