
// Appended to kit/crates/web/tests/walls.rs by os/tests/web-walls-hosted (T2783), for that trial only: it
// uses that file's helpers. It holds a page open while the trial looks at it from outside, and opens a
// second one when a file `again` appears in the app's data.
#[test]
#[ignore = "os/tests/web-walls-hosted's own"]
fn held() {
    let engine = engine();
    let address = serve("127.0.0.1");
    let say = |name: &str, page: &Page, told: &mut bool| {
        for event in page.view.hear() {
            match event {
                Event::State(state) if state.standing == Standing::Stopped => println!("{name}STOPPED"),
                Event::FirstPicture { .. } if !*told => (*told, _) = (true, println!("{name}HELD")),
                Event::LoadFailed { reason, .. } if !*told => (*told, _) = (true, println!("{name}NO PAGE: {reason}")),
                _ => {}
            }
        }
    };
    let again = PathBuf::from(std::env::var_os("XDG_DATA_HOME").unwrap()).join("again");
    let (first, mut said) = (open(&engine, &address), false);
    let mut second: Option<(Page, bool)> = None;
    let end = Instant::now() + Duration::from_secs(150);
    while Instant::now() < end {
        say("", &first, &mut said);
        match &mut second {
            Some((page, told)) => say("SECOND ", page, told),
            None if again.exists() => second = Some((open(&engine, &address), false)),
            None => {}
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    engine.quit();
}
