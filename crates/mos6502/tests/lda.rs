mod common;
use common::booted;

use chip::Processor;
use mos6502::{BusCycle, Cpu, Input};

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

#[test]
fn lda_zero_page_reads_through_the_operand_address() {
    let (cpu, out) = booted().tick(Input::data(0xA5));
    assert_eq!(out, BusCycle::read(0x8001));

    let (cpu, out) = cpu.tick(Input::data(0x10)); // operand: an address
    assert_eq!(out, BusCycle::read(0x0010));

    let (cpu, out) = cpu.tick(Input::data(0x42));
    assert_eq!(out, BusCycle::fetch(0x8002));
    assert_eq!(cpu.a(), 0x42);
}

#[test]
fn lda_zero_page_x_adds_the_index_to_the_address() {
    // LDX #$05
    let (cpu, _) = booted().tick(Input::data(0xA2));
    let (cpu, _) = cpu.tick(Input::data(0x05));

    let (cpu, out) = cpu.tick(Input::data(0xB5)); // LDA $10,X
    assert_eq!(out, BusCycle::read(0x8003));

    let (cpu, out) = cpu.tick(Input::data(0x10)); // base address
    assert_eq!(out, BusCycle::read(0x0010)); // value is thrown away

    let (cpu, out) = cpu.tick(Input::data(0xFF)); // junk, must be ignored
    assert_eq!(out, BusCycle::read(0x0015));

    let (cpu, out) = cpu.tick(Input::data(0x42));
    assert_eq!(out, BusCycle::fetch(0x8004));
    assert_eq!(cpu.a(), 0x42);
}

#[test]
fn lda_absolute_reads_from_a_two_byte_address() {
    let (cpu, out) = booted().tick(Input::data(0xAD)); // LDA $1234
    assert_eq!(out, BusCycle::read(0x8001));

    let (cpu, out) = cpu.tick(Input::data(0x34)); // address low
    assert_eq!(out, BusCycle::read(0x8002));

    let (cpu, out) = cpu.tick(Input::data(0x12)); // address high
    assert_eq!(out, BusCycle::read(0x1234));

    let (cpu, out) = cpu.tick(Input::data(0x42)); // value at $1234
    assert_eq!(out, BusCycle::fetch(0x8003));
    assert_eq!(cpu.a(), 0x42);
}

/// A booted CPU that has run LDX #$05 and just fetched at $8002.
fn with_x_5() -> Cpu {
    let (cpu, _) = booted().tick(Input::data(0xA2));
    let (cpu, _) = cpu.tick(Input::data(0x05));
    cpu
}

#[test]
fn lda_absolute_x_adds_the_index() {
    let (cpu, out) = with_x_5().tick(Input::data(0xBD)); // LDA $1234,X
    assert_eq!(out, BusCycle::read(0x8003));

    let (cpu, out) = cpu.tick(Input::data(0x34));
    assert_eq!(out, BusCycle::read(0x8004));

    let (cpu, out) = cpu.tick(Input::data(0x12));
    assert_eq!(out, BusCycle::read(0x1239));

    let (cpu, out) = cpu.tick(Input::data(0x42));
    assert_eq!(out, BusCycle::fetch(0x8005));
    assert_eq!(cpu.a(), 0x42);
}

#[test]
fn lda_absolute_x_takes_an_extra_cycle_across_a_page() {
    let (cpu, _) = with_x_5().tick(Input::data(0xBD)); // LDA $12FF,X
    let (cpu, _) = cpu.tick(Input::data(0xFF));

    let (cpu, out) = cpu.tick(Input::data(0x12));
    assert_eq!(out, BusCycle::read(0x1204)); // carry not applied yet

    let (cpu, out) = cpu.tick(Input::data(0x99)); // wrong value, ignored
    assert_eq!(out, BusCycle::read(0x1304));

    let (cpu, out) = cpu.tick(Input::data(0x42));
    assert_eq!(out, BusCycle::fetch(0x8005));
    assert_eq!(cpu.a(), 0x42);
}

/// A booted CPU that has run LDY #$05 and just fetched at $8002.
fn with_y_5() -> Cpu {
    let (cpu, _) = booted().tick(Input::data(0xA0));
    let (cpu, _) = cpu.tick(Input::data(0x05));
    cpu
}

#[test]
fn lda_absolute_y_adds_the_index() {
    let (cpu, out) = with_y_5().tick(Input::data(0xB9)); // LDA $1234,Y
    assert_eq!(out, BusCycle::read(0x8003));

    let (cpu, out) = cpu.tick(Input::data(0x34));
    assert_eq!(out, BusCycle::read(0x8004));

    let (cpu, out) = cpu.tick(Input::data(0x12));
    assert_eq!(out, BusCycle::read(0x1239));

    let (cpu, out) = cpu.tick(Input::data(0x42));
    assert_eq!(out, BusCycle::fetch(0x8005));
    assert_eq!(cpu.a(), 0x42);
}

#[test]
fn lda_absolute_y_takes_an_extra_cycle_across_a_page() {
    let (cpu, _) = with_y_5().tick(Input::data(0xB9)); // LDA $12FF,Y
    let (cpu, _) = cpu.tick(Input::data(0xFF));

    let (cpu, out) = cpu.tick(Input::data(0x12));
    assert_eq!(out, BusCycle::read(0x1204)); // carry not applied yet

    let (cpu, out) = cpu.tick(Input::data(0x99)); // wrong value, ignored
    assert_eq!(out, BusCycle::read(0x1304));

    let (cpu, out) = cpu.tick(Input::data(0x42));
    assert_eq!(out, BusCycle::fetch(0x8005));
    assert_eq!(cpu.a(), 0x42);
}

#[test]
fn lda_indexed_indirect_follows_a_pointer_in_zero_page() {
    let (cpu, out) = with_x_5().tick(Input::data(0xA1)); // LDA ($20,X)
    assert_eq!(out, BusCycle::read(0x8003));

    let (cpu, out) = cpu.tick(Input::data(0x20));
    assert_eq!(out, BusCycle::read(0x0020)); // thrown away

    let (cpu, out) = cpu.tick(Input::data(0xFF));
    assert_eq!(out, BusCycle::read(0x0025)); // pointer low

    let (cpu, out) = cpu.tick(Input::data(0x34));
    assert_eq!(out, BusCycle::read(0x0026)); // pointer high

    let (cpu, out) = cpu.tick(Input::data(0x12));
    assert_eq!(out, BusCycle::read(0x1234)); // the value

    let (cpu, out) = cpu.tick(Input::data(0x42));
    assert_eq!(out, BusCycle::fetch(0x8004));
    assert_eq!(cpu.a(), 0x42);
}

#[test]
fn lda_indirect_indexed_adds_y_to_the_pointer() {
    let (cpu, out) = with_y_5().tick(Input::data(0xB1)); // LDA ($30),Y
    assert_eq!(out, BusCycle::read(0x8003));

    let (cpu, out) = cpu.tick(Input::data(0x30));
    assert_eq!(out, BusCycle::read(0x0030)); // pointer low

    let (cpu, out) = cpu.tick(Input::data(0x34));
    assert_eq!(out, BusCycle::read(0x0031)); // pointer high

    let (cpu, out) = cpu.tick(Input::data(0x12));
    assert_eq!(out, BusCycle::read(0x1239)); // $1234 + Y

    let (cpu, out) = cpu.tick(Input::data(0x42));
    assert_eq!(out, BusCycle::fetch(0x8004));
    assert_eq!(cpu.a(), 0x42);
}

#[test]
fn lda_indirect_indexed_takes_an_extra_cycle_across_a_page() {
    let (cpu, _) = with_y_5().tick(Input::data(0xB1)); // LDA ($40),Y
    let (cpu, _) = cpu.tick(Input::data(0x40));
    let (cpu, _) = cpu.tick(Input::data(0xFF)); // pointer low

    let (cpu, out) = cpu.tick(Input::data(0x12)); // pointer high
    assert_eq!(out, BusCycle::read(0x1204)); // carry not applied yet

    let (cpu, out) = cpu.tick(Input::data(0x99)); // wrong value, ignored
    assert_eq!(out, BusCycle::read(0x1304));

    let (cpu, out) = cpu.tick(Input::data(0x42));
    assert_eq!(out, BusCycle::fetch(0x8004));
    assert_eq!(cpu.a(), 0x42);
}
