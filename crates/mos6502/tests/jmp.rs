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

#[test]
fn jmp_indirect_never_carries_into_the_pointer_high_byte() {
    // (pointer, where the high byte of the target is read from)
    let cases = [
        (0x0210_u16, 0x0211_u16), // ordinary
        (0x02FF, 0x0200),         // page-wrap bug
    ];

    for (pointer, high_addr) in cases {
        let [lo, hi] = pointer.to_le_bytes();
        let script = [
            (0x6C, BusCycle::read(0x8001)),
            (lo, BusCycle::read(0x8002)),
            (hi, BusCycle::read(pointer)),
            (0x34, BusCycle::read(high_addr)),
            (0x12, BusCycle::fetch(0x1234)),
        ];

        script.iter().fold(booted(), |cpu, &(data, expected)| {
            let (cpu, bus) = cpu.tick(Input::data(data));
            assert_eq!(bus, expected, "pointer {pointer:#06x}");
            cpu
        });
    }
}
