mod common;

use common::booted;

use chip::Processor;
use mos6502::{BusCycle, Input};

#[test]
fn bne_not_taken_takes_two_cycles() {
    let (cpu, _) = booted().tick(Input::data(0xA9)); // LDA #$00 sets Z
    let (cpu, _) = cpu.tick(Input::data(0x00));

    let (cpu, out) = cpu.tick(Input::data(0xD0));
    assert_eq!(out, BusCycle::read(0x8003));

    let (_, out) = cpu.tick(Input::data(0x10));
    assert_eq!(out, BusCycle::fetch(0x8004));
}

#[test]
fn bne_taken_takes_three_cycles() {
    let (cpu, out) = booted().tick(Input::data(0xD0));
    assert_eq!(out, BusCycle::read(0x8001));

    let (cpu, out) = cpu.tick(Input::data(0x05));
    assert_eq!(out, BusCycle::read(0x8002)); // thrown away

    let (_, out) = cpu.tick(Input::data(0xFF));
    assert_eq!(out, BusCycle::fetch(0x8007));
}

#[test]
fn bne_backwards_across_a_page_takes_four_cycles() {
    let (cpu, _) = booted().tick(Input::data(0xD0));
    let (cpu, _) = cpu.tick(Input::data(0xFB)); // -5

    let (cpu, out) = cpu.tick(Input::data(0xFF));
    assert_eq!(out, BusCycle::read(0x80FD)); // high byte not fixed yet

    let (_, out) = cpu.tick(Input::data(0xFF));
    assert_eq!(out, BusCycle::fetch(0x7FFD));
}

#[test]
fn each_branch_follows_its_flag() {
    const N: (&[u8], &[u8]) = (&[0xA9, 0x80], &[0xA9, 0x01]);
    const V: (&[u8], &[u8]) = (
        &[0x18, 0, 0xA9, 0x7F, 0x69, 0x01],
        &[0x18, 0, 0xA9, 0x01, 0x69, 0x01],
    );
    const C: (&[u8], &[u8]) = (&[0x38, 0], &[0x18, 0]);
    const Z: (&[u8], &[u8]) = (&[0xA9, 0x00], &[0xA9, 0x01]);

    // (opcode, (flag set, flag clear), taken when set)
    let cases = [
        (0x10, N, false), // BPL
        (0x30, N, true),  // BMI
        (0x50, V, false), // BVC
        (0x70, V, true),  // BVS
        (0x90, C, false), // BCC
        (0xB0, C, true),  // BCS
        (0xD0, Z, false), // BNE
        (0xF0, Z, true),  // BEQ
    ];

    for (opcode, (set, clear), when) in cases {
        for (setup, flag) in [(set, true), (clear, false)] {
            let cpu = setup
                .iter()
                .fold(booted(), |cpu, &b| cpu.tick(Input::data(b)).0);
            let (cpu, _) = cpu.tick(Input::data(opcode));
            let (_, out) = cpu.tick(Input::data(0x05));

            // Not taken goes straight to the next fetch.
            assert_eq!(!out.sync, flag == when, "{opcode:#04x} with flag {flag}");
        }
    }
}
