mod common;
use common::booted;

use chip::Processor;
use mos6502::{BusCycle, Input};

#[test]
fn compare_immediate_sets_flags_and_changes_nothing() {
    // (register, operand, carry, zero, negative)
    let cases = [
        (0x42, 0x42, true, true, false),
        (0x42, 0x41, true, false, false),
        (0x41, 0x42, false, false, true),
        (0x80, 0x01, true, false, false),
        (0x01, 0x80, false, false, true),
        (0xFF, 0x00, true, false, true),
    ];
    // (load opcode, compare opcode)
    let registers = [(0xA9, 0xC9), (0xA2, 0xE0), (0xA0, 0xC0)];

    for (load, compare) in registers {
        for (value, operand, c, z, n) in cases {
            let (cpu, _) = booted().tick(Input::data(load));
            let (cpu, _) = cpu.tick(Input::data(value));
            let (cpu, _) = cpu.tick(Input::data(compare));
            let (cpu, out) = cpu.tick(Input::data(operand));

            let case = format!("{compare:#04x}: {value:#04x} vs {operand:#04x}");
            assert_eq!(out, BusCycle::fetch(0x8004), "{case}");
            assert_eq!(
                (cpu.carry(), cpu.zero(), cpu.negative()),
                (c, z, n),
                "{case}"
            );

            let register = match load {
                0xA9 => cpu.a(),
                0xA2 => cpu.x(),
                _ => cpu.y(),
            };
            assert_eq!(register, value, "{case}");
        }
    }
}
