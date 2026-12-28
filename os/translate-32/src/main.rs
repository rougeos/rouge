//! The program itself: everything is in the library, but for what only a program may define.
#![no_std]
#![no_main]

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    translate_32::border::start::give_up("a fault of the translator's own")
}

translate_32::program_start!();
