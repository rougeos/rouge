"""Trial only (T3192): times the helper, and, where /tmp/t3192-early exists, connects it at its start."""
p = "../desktop/system-trial/helper/src/session.rs"
s = open(p).read()


def sub(a, b):
    global s
    assert a in s, a
    s = s.replace(a, b, 1)


sub('''    let mut next = Instant::now();
    loop {''', '''    let mut next = Instant::now();
    let t = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
    if std::path::Path::new("/tmp/t3192-early").exists() {
        connected(&mut conn).await;
        eprintln!("[t3192] helper connected-early {}", t());
    }
    loop {''')
sub('''                    is_watched = is_asked;''', '''                    is_watched = is_asked;
                    eprintln!("[t3192] helper watch {is_asked} {}", t());''')
sub('''            let told = match connected(&mut conn).await {
                Some(conn) => read(conn, group_of, is_work).await,''', '''            let had = conn.is_some();
            let got = connected(&mut conn).await;
            eprintln!("[t3192] helper bus {} {}", if had { "had" } else { "made" }, t());
            let told = match got {
                Some(conn) => read(conn, group_of, is_work).await,''')
sub('''            if line != said {''', '''            eprintln!("[t3192] helper read {}", t());
            if line != said {''')
open(p, "w").write(s)
