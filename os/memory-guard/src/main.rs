//! rouge-memory, the memory guard's service; see lib.rs.

use rouge_memory::service;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let done = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["watch"] => service::run(false),
        ["pause"] => service::run(true),
        ["thaw"] => service::thaw(),
        _ => {
            rouge_peer::log!("usage: rouge-memory watch|pause|thaw");
            std::process::exit(2);
        }
    };
    if let Err(e) = done {
        rouge_peer::log!("{e}");
        std::process::exit(1);
    }
}
