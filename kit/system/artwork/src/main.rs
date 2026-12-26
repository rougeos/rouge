//! `kit-artwork`: one picture for one request, then it ends (lib.rs). Started by the socket of the
//! account's service manager, one instance a request, the connection as its standard input.
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    kit_artwork::run(kit_artwork::Outside { decoder: Path::new("/usr/libexec/rouge/picture-helper").into(), group_of: kit_artwork::process::group_of })
}
