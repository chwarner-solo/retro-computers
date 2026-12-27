mod common;
use common::booted;

use chip::Processor;
use mos6502::{BusCycle, Input};

#[test]
fn clc_takes_two_cycles_and_does_not_consume_the_next_byte() {
    let (cpu, out) = booted().tick(Input::data(0x18)); // CLC
    assert_eq!(out, BusCycle::read(0x8001)); // read and discarded

    let (_, out) = cpu.tick(Input::data(0xA9));
    assert_eq!(out, BusCycle::fetch(0x8001));
}

#[test]
fn clc_clears_the_carry_that_sec_set() {
    let (cpu, _) = booted().tick(Input::data(0x38)); // SEC
    let (cpu, _) = cpu.tick(Input::data(0x00));
    assert!(cpu.carry());

    let (cpu, _) = cpu.tick(Input::data(0x18)); // CLC
    let (cpu, _) = cpu.tick(Input::data(0x00));
    assert!(!cpu.carry());
}
