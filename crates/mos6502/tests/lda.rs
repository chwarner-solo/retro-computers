use chip::Processor;
use mos6502::{BusCycle, Cpu, Input};

/// a CPU that has just reqeust its first opcode at $8000.
fn booted() -> Cpu {
    let (cpu, _) = Cpu::reset().tick(Input::default());
    let (cpu, _) = cpu.tick(Input::data(0x00));
    let (cpu, _) = cpu.tick(Input::data(0x80));
    cpu
}

fn lda(value: u8) -> Cpu {
    let (cpu, _) = booted().tick(Input::data(0xA9));
    let (cpu, _) = cpu.tick(Input::data(value));
    cpu
}

#[test]
fn lda_immediate_loads_the_accumulator() {
    let (cpu, out) = booted().tick(Input::data(0xA9)); // opcode
    assert_eq!(out, BusCycle::read(0x8001));

    let (cpu, out) = cpu.tick(Input::data(0x42)); //operand
    assert_eq!(out, BusCycle::fetch(0x8002));
    assert_eq!(cpu.a(), 0x42);
}

#[test]
fn lda_sets_zero_and_negative_from_the_value() {
    // (value, zero, negative)
    let cases = [
        (0x00, true, false),
        (0x42, false, false),
        (0x80, false, true),
    ];

    for (value, zero, negative) in cases {
        let cpu = lda(value);
        assert_eq!(cpu.zero(), zero, "Z for {value:#04x}");
        assert_eq!(cpu.negative(), negative, "N for {value:#04x}");
    }
}
