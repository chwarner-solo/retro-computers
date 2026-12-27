mod common;
use common::booted;

use chip::Processor;
use mos6502::{BusCycle, Input};

#[test]
fn implied_instructions_are_one_byte_and_two_cycles() {
    let opcodes = [
        0x18, 0x38, 0x58, 0x78, 0xD8, 0xF8, // flags
        0x9A, 0xBA, // stack pointer transfers
        0x88, 0xC8, 0xCA, 0xE8, // inc and dec
    ];

    for opcode in opcodes {
        let (cpu, out) = booted().tick(Input::data(opcode));
        assert_eq!(out, BusCycle::read(0x8001), "{opcode:#04x}");

        let (_, out) = cpu.tick(Input::data(0x00));
        assert_eq!(out, BusCycle::fetch(0x8001), "{opcode:#04x}");
    }
}
