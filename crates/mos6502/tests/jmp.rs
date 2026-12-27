mod common;
use common::booted;

use chip::Processor;
use mos6502::{BusCycle, Input};

#[test]
fn jmp_absolute_fetches_from_the_target() {
    let (cpu, out) = booted().tick(Input::data(0x4C)); // JMP $1234
    assert_eq!(out, BusCycle::read(0x8001));

    let (cpu, out) = cpu.tick(Input::data(0x34));
    assert_eq!(out, BusCycle::read(0x8002));

    let (_, out) = cpu.tick(Input::data(0x12));
    assert_eq!(out, BusCycle::fetch(0x1234));
}
