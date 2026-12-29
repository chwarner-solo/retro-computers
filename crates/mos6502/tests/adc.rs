mod common;
use common::booted;

use chip::Processor;
use mos6502::Input;

#[test]
fn adc_immediate_adds_with_carry() {
    // (a, carry in, operand) -> (result, carry, overflow, zero, negative)
    let cases = [
        (0x01, false, 0x01, 0x02, false, false, false, false),
        (0x01, true, 0x01, 0x03, false, false, false, false),
        (0xFF, false, 0x01, 0x00, true, false, true, false),
        (0x7F, false, 0x01, 0x80, false, true, false, true),
        (0x80, false, 0x80, 0x00, true, true, true, false),
        (0x80, false, 0xFF, 0x7F, true, true, false, false),
        (0x50, false, 0x90, 0xE0, false, false, false, true),
    ];

    for (a, carry_in, m, result, c, v, z, n) in cases {
        let set_carry = if carry_in { 0x38 } else { 0x18 }; // SEC or CLC
        let program = [set_carry, 0x00, 0xA9, a, 0x69, m];

        let cpu = program
            .iter()
            .fold(booted(), |cpu, &byte| cpu.tick(Input::data(byte)).0);

        assert_eq!(
            (
                cpu.a(),
                cpu.carry(),
                cpu.overflow(),
                cpu.zero(),
                cpu.negative()
            ),
            (result, c, v, z, n),
            "{a:#04x} + {m:#04x} + {carry_in}"
        );
    }
}
#[test]
fn sbc_immediate_subtracts_with_borrow() {
    // carry setup, a, m, expected, carry, overflow
    let cases = [
        (0x38, 0x50, 0x10, 0x40, true, false),
        (0x18, 0x50, 0x10, 0x3F, true, false), // carry clear borrows one
        (0x38, 0x10, 0x20, 0xF0, false, false),
        (0x38, 0x50, 0xB0, 0xA0, false, true),
        (0x38, 0xD0, 0x70, 0x60, true, true),
    ];

    for (setup, a, m, expected, carry, overflow) in cases {
        let cpu = [setup, 0, 0xA9, a, 0xE9, m]
            .iter()
            .fold(booted(), |cpu, &b| cpu.tick(Input::data(b)).0);

        assert_eq!(
            (cpu.a(), cpu.carry(), cpu.overflow()),
            (expected, carry, overflow),
            "{a:#04x} - {m:#04x}"
        );
    }
}
