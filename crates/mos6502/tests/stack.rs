mod common;
use common::booted;

use chip::Processor;
use mos6502::{Cpu, Input};

fn run(cpu: Cpu, bytes: &[u8]) -> Cpu {
    bytes.iter().fold(cpu, |cpu, &b| cpu.tick(Input::data(b)).0)
}

#[test]
fn txs_sets_the_stack_pointer_without_touching_flags() {
    // LDX #$80, LDA #$00 (sets Z), TXS
    let cpu = run(booted(), &[0xA2, 0x80, 0xA9, 0x00, 0x9A, 0x00]);
    assert_eq!(cpu.sp(), 0x80);
    assert!(cpu.zero());
    assert!(!cpu.negative());
}

#[test]
fn tsx_copies_it_back_and_sets_flags() {
    // LDX #$80, TXS, LDX #$00, TSX
    let cpu = run(booted(), &[0xA2, 0x80, 0x9A, 0x00, 0xA2, 0x00, 0xBA, 0x00]);
    assert_eq!(cpu.x(), 0x80);
    assert!(cpu.negative());
    assert!(!cpu.zero());
}
