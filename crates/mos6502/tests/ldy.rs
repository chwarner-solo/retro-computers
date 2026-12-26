mod common;

use chip::Processor;
use mos6502::{BusCycle, Cpu, Input};

use common::booted;

#[test]
fn ldy_immediate_loads_y_and_sets_flags() {
    let cpu = booted();

    let (cpu, out) = cpu.tick(Input::data(0xA0));
    assert_eq!(out, BusCycle::read(0x8001));

    let (cpu, out) = cpu.tick(Input::data(0x00));
    assert_eq!(out, BusCycle::fetch(0x8002));
    assert_eq!(cpu.y(), 0x00);
    assert!(cpu.zero());
    assert!(!cpu.negative());
}
