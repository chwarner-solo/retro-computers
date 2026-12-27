mod common;
use common::booted;

use chip::Processor;
use mos6502::{Cpu, Input};

#[test]
fn register_increments_and_decrements_wrap_and_set_flags() {
    // (load, opcode, register, start, result, zero, negative)
    let cases: [(u8, u8, fn(&Cpu) -> u8, u8, u8, bool, bool); 6] = [
        (0xA2, 0xCA, Cpu::x, 0x01, 0x00, true, false), // DEX
        (0xA2, 0xCA, Cpu::x, 0x00, 0xFF, false, true),
        (0xA0, 0x88, Cpu::y, 0x00, 0xFF, false, true), // DEY
        (0xA2, 0xE8, Cpu::x, 0xFF, 0x00, true, false), // INX
        (0xA0, 0xC8, Cpu::y, 0x7F, 0x80, false, true), // INY
        (0xA0, 0xC8, Cpu::y, 0x01, 0x02, false, false),
    ];

    for (load, opcode, register, start, result, zero, negative) in cases {
        let cpu = [load, start, opcode, 0x00]
            .iter()
            .fold(booted(), |cpu, &b| cpu.tick(Input::data(b)).0);

        assert_eq!(
            (register(&cpu), cpu.zero(), cpu.negative()),
            (result, zero, negative),
            "{opcode:#04x} on {start:#04x}"
        );
    }
}
