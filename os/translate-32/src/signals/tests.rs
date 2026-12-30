use super::frames::tag_of;
use super::segment_load::{decode_segment_load, From};
use super::told::{info_for_program, kind, Kind};
use super::*;
use crate::border::plain::Plain;
use crate::layouts::signals::SignalInfo64;
use crate::segments::Register;

const REGISTERS: [u32; 8] = [0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80];

fn decoded(code: &[u8]) -> Option<(From, Register, u32, usize)> {
    let mut bytes = [0x90; 12];
    bytes[..code.len()].copy_from_slice(code);
    decode_segment_load(&bytes, &REGISTERS).map(|it| (it.from, it.into, it.popped, it.length))
}

#[test]
fn decodes_each_way_to_load_a_segment() {
    // mov %eax, %gs
    assert_eq!(decoded(&[0x8e, 0xe8]), Some((From::Value(0x10), Register::Gs, 0, 2)));
    // mov %bx, %fs, with the prefix for 16 bits
    assert_eq!(decoded(&[0x66, 0x8e, 0xe3]), Some((From::Value(0x40), Register::Fs, 0, 3)));
    // mov (%ecx), %gs
    assert_eq!(decoded(&[0x8e, 0x29]), Some((From::Memory(0x20), Register::Gs, 0, 2)));
    // mov -4(%ebp), %fs
    assert_eq!(decoded(&[0x8e, 0x65, 0xfc]), Some((From::Memory(0x5c), Register::Fs, 0, 3)));
    // mov 0x100(%esp), %gs
    assert_eq!(decoded(&[0x8e, 0xac, 0x24, 0, 1, 0, 0]), Some((From::Memory(0x150), Register::Gs, 0, 7)));
    // mov 8(%eax,%ecx,4), %gs
    assert_eq!(decoded(&[0x8e, 0x6c, 0x88, 8]), Some((From::Memory(0x98), Register::Gs, 0, 4)));
    // mov 0x1234, %gs
    assert_eq!(decoded(&[0x8e, 0x2d, 0x34, 0x12, 0, 0]), Some((From::Memory(0x1234), Register::Gs, 0, 6)));
    // mov 0x10(,%edx,2), %fs
    assert_eq!(decoded(&[0x8e, 0x24, 0x55, 0x10, 0, 0, 0]), Some((From::Memory(0x70), Register::Fs, 0, 7)));
    // pop %gs, pop %fs
    assert_eq!(decoded(&[0x0f, 0xa9]), Some((From::Memory(0x50), Register::Gs, 4, 2)));
    assert_eq!(decoded(&[0x0f, 0xa1]), Some((From::Memory(0x50), Register::Fs, 4, 2)));
}

#[test]
fn a_load_can_read_through_a_segment() {
    let mut code = [0x90; 12];
    // mov %gs:0xfffffffc, %fs
    code[..7].copy_from_slice(&[0x65, 0x8e, 0x25, 0xfc, 0xff, 0xff, 0xff]);
    let load = decode_segment_load(&code, &REGISTERS).unwrap();
    assert_eq!(
        (load.from, load.through, load.into),
        (From::Memory(0xffff_fffc), Some(Register::Gs), Register::Fs)
    );
}

#[test]
fn leaves_every_other_instruction_alone() {
    assert_eq!(decoded(&[0x8e, 0xd8]), None, "mov %eax, %ds");
    assert_eq!(decoded(&[0xf4]), None, "hlt");
    assert_eq!(decoded(&[0x0f, 0xa2]), None, "cpuid");
    assert_eq!(decoded(&[0x66; 12]), None, "nothing but prefixes");
}

#[test]
fn a_signals_fields_depend_on_who_sent_it() {
    assert_eq!(kind(SEGV, 1), Kind::Fault);
    assert_eq!(kind(SEGV, 0), Kind::Queued);
    assert_eq!(kind(SEGV, 0x80), Kind::Queued);
    assert_eq!(kind(CHLD, 1), Kind::Child);
    assert_eq!(kind(10, -2), Kind::Timer);
    assert_eq!(kind(10, -1), Kind::Queued);
}

#[test]
fn a_child_is_told_of_with_its_times() {
    let mut info = SignalInfo64::zero();
    (info.signal, info.code) = (CHLD, 1);
    info.rest[..7].copy_from_slice(&[100, 1000, 5, 0, 7, 0, 9]);
    assert_eq!(info_for_program(&info).rest[..6], [100, 1000, 5, 7, 9, 0]);
}

#[test]
fn the_oldest_unit_tells_what_its_registers_hold() {
    let one = [0, 0, 0, 0, 0, 0, 0, 0x80, 0xff, 0x3f];
    assert_eq!(tag_of(true, &one), 0);
    assert_eq!(tag_of(true, &[0; 10]), 1);
    assert_eq!(tag_of(false, &one), 3);
    let infinite = [0, 0, 0, 0, 0, 0, 0, 0x80, 0xff, 0x7f];
    assert_eq!(tag_of(true, &infinite), 2);
}

#[test]
fn a_change_is_seen_whole() {
    let actions = Actions::new();
    let action = Action { handler: 5, flags: 6, restorer: 7, mask: 8 };
    actions.slots[10].write(action);
    assert_eq!(actions.of(10), action);
    assert_eq!(actions.of(11), Action::DEFAULT);
}
