mod common;
use chip::Processor;
use common::booted;
use mos6502::{Cpu, Input};

const CLC: u8 = 0x18;
const SEC: u8 = 0x38;

fn decimal(carry: u8, a: u8, opcode: u8, m: u8) -> Cpu {
    // SED, CLC or SEC, LDA #a, op #m
    [0xF8, 0, carry, 0, 0xA9, a, opcode, m]
        .iter()
        .fold(booted(), |cpu, &b| cpu.tick(Input::data(b)).0)
}

#[test]
fn decimal_add_and_subtract() {
    // carry, a, opcode, m, expected, carry out
    let cases = [
        (CLC, 0x55, 0x69, 0x55, 0x10, true),
        (SEC, 0x99, 0x69, 0x99, 0x99, true),
        (CLC, 0x19, 0x69, 0x28, 0x47, false),
        (SEC, 0x42, 0xE9, 0x13, 0x29, true),
        (CLC, 0x50, 0xE9, 0x10, 0x39, true),
        (SEC, 0x10, 0xE9, 0x20, 0x90, false),
        (CLC, 0x00, 0xE9, 0x00, 0x99, false),
    ];

    for (carry, a, opcode, m, expected, carry_out) in cases {
        let cpu = decimal(carry, a, opcode, m);
        assert_eq!(
            (cpu.a(), cpu.carry()),
            (expected, carry_out),
            "{a:#04x} {opcode:#04x} {m:#04x}"
        );
    }
}

#[test]
fn nmos_decimal_add_has_odd_flags() {
    let cpu = decimal(CLC, 0x99, 0x69, 0x01);

    assert_eq!(cpu.a(), 0x00);
    assert!(!cpu.zero()); // binary sum is $9A
    assert!(cpu.negative()); // half-adjusted result is $A0
}
