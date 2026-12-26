mod common;

use chip::Processor;
use common::booted;
use mos6502::{BusCycle, Input};

#[test]
fn sta_zero_page_writes_the_accumulator() {
    // LDA #$80
    let (cpu, _) = booted().tick(Input::data(0xA9));
    let (cpu, _) = cpu.tick(Input::data(0x80));

    let (cpu, out) = cpu.tick(Input::data(0x85)); // STA zp
    assert_eq!(out, BusCycle::read(0x8003));

    let (cpu, out) = cpu.tick(Input::data(0x10)); // address
    assert_eq!(out, BusCycle::write(0x0010, 0x80));

    let (cpu, out) = cpu.tick(Input::default()); // nothing to consume
    assert_eq!(out, BusCycle::fetch(0x8004));
    assert!(cpu.negative(), "Stores leave flags along");
}
