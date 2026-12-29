//! `rouge-menus`: the desktop's reader of the apps' menus (lib.rs).
use std::process::ExitCode;

fn main() -> ExitCode {
    rouge_menus::run(kit_artwork::process::group_of, rouge_menus::IMAGE_FOLDER.into())
}
