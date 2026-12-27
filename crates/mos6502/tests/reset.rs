mod common;
use common::booted;

use chip::Processor;
use mos6502::{BusCycle, Cpu, Input};

#[test]
fn reset_fetches_first_opecode_from_the_vector() {
    let cpu = Cpu::reset();

    let (cpu, out) = cpu.tick(Input::default());
    assert_eq!(out, BusCycle::read(0xFFFC)); // vector low

    let (cpu, out) = cpu.tick(Input::data(0x00));
    assert_eq!(out, BusCycle::read(0xFFFD)); // vector high

    let (_, out) = cpu.tick(Input::data(0x80));
    assert_eq!(out, BusCycle::fetch(0x8000)); // first opcode.
}

#[test]
fn power_on_presets_stack_pointer_and_masks_interrupts() {
    let cpu = booted();
    assert_eq!(cpu.sp(), 0xFD);
    assert!(cpu.interrupt_disable());
}
