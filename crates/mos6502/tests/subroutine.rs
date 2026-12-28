mod common;
use chip::Processor;
use common::booted;
use mos6502::{BusCycle, Input};

#[test]
fn jsr_pushes_the_address_of_its_last_byte() {
    // JSR $1234 at $8000
    let script = [
        (0x20, BusCycle::read(0x8001)),
        (0x34, BusCycle::read(0x01FD)),
        (0x00, BusCycle::write(0x01FD, 0x80)),
        (0x00, BusCycle::write(0x01FC, 0x02)),
        (0x00, BusCycle::read(0x8002)),
        (0x12, BusCycle::fetch(0x1234)),
    ];

    let cpu = script
        .iter()
        .enumerate()
        .fold(booted(), |cpu, (i, &(data, expected))| {
            let (cpu, bus) = cpu.tick(Input::data(data));
            assert_eq!(bus, expected, "tick {i}");
            cpu
        });

    assert_eq!(cpu.sp(), 0xFB);
}
