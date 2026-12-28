mod common;
use chip::Processor;
use common::booted;
use mos6502::Input;

#[test]
fn accumulator_shifts_and_rotates() {
    const CLC: u8 = 0x18;
    const SEC: u8 = 0x38;

    // carry setup, opcode, a, expected, carry out
    let cases = [
        (SEC, 0x0A, 0x81, 0x02, true),  // ASL ignores carry in
        (SEC, 0x4A, 0x01, 0x00, true),  // LSR ignores carry in
        (SEC, 0x2A, 0x40, 0x81, false), // ROL takes carry into bit 0
        (SEC, 0x6A, 0x02, 0x81, false), // ROR takes carry into bit 7
        (CLC, 0x2A, 0x80, 0x00, true),
        (CLC, 0x6A, 0x01, 0x00, true),
    ];

    for (setup, opcode, a, expected, carry) in cases {
        let cpu = [setup, 0, 0xA9, a, opcode, 0]
            .iter()
            .fold(booted(), |cpu, &b| cpu.tick(Input::data(b)).0);

        assert_eq!(
            (cpu.a(), cpu.carry(), cpu.zero(), cpu.negative()),
            (expected, carry, expected == 0, expected & 0x80 != 0),
            "{opcode:#04x} on {a:#04x}"
        );
    }
}
