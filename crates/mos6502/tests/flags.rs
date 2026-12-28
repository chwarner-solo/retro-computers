mod common;
use common::booted;

use chip::Processor;
use mos6502::{Cpu, Input};

#[test]
fn flag_instructions_set_and_clear() {
    let cases: [(u8, u8, fn(&Cpu) -> bool); 3] = [
        (0x38, 0x18, Cpu::carry),             // SEC, CLC
        (0xF8, 0xD8, Cpu::decimal),           // SED, CLD
        (0x78, 0x58, Cpu::interrupt_disable), // SEI, CLI
    ];

    for (set, clear, flag) in cases {
        let (cpu, _) = booted().tick(Input::data(set));
        let (cpu, _) = cpu.tick(Input::data(0x00));
        assert!(flag(&cpu), "set {set:#04x}");

        let (cpu, _) = cpu.tick(Input::data(clear));
        let (cpu, _) = cpu.tick(Input::data(0x00));
        assert!(!flag(&cpu), "clear {clear:#04x}");
    }
}

#[test]
fn clv_clears_overflow() {
    // LDA #$7F, ADC #$01 (overflows), CLV
    let cpu = [0xA9, 0x7F, 0x69, 0x01, 0xB8, 0]
        .iter()
        .fold(booted(), |cpu, &b| cpu.tick(Input::data(b)).0);

    assert!(!cpu.overflow());
}
