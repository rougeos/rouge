//! Smithay's anvil with only its udev backend: the same start as anvil's
//! own main.rs (smithay/anvil/src/main.rs), without the other backends.
//! Run as `anvil --tty-udev`, from a VT with a seat (a logind session; rouge-test-graphics).

fn main() {
    if let Ok(env_filter) = tracing_subscriber::EnvFilter::try_from_default_env() {
        tracing_subscriber::fmt().compact().with_env_filter(env_filter).init();
    } else {
        tracing_subscriber::fmt().compact().init();
    }
    match std::env::args().nth(1).as_deref() {
        Some("--tty-udev") => anvil::udev::run_udev(),
        _ => {
            eprintln!("usage: anvil --tty-udev");
            std::process::exit(2);
        }
    }
}
