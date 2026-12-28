mod common;
use chip::Processor;
use common::booted;
use mos6502::{BusCycle, Input};

#[test]
fn pha_then_pla_round_trips_through_page_one() {
    // (byte on the data bus, bus cycle the CPU asks for next)
    let script = [
        (0xA9, BusCycle::read(0x8001)), // LDA #$80
        (0x80, BusCycle::fetch(0x8002)),
        (0x48, BusCycle::read(0x8003)), // PHA
        (0x00, BusCycle::write(0x01FD, 0x80)),
        (0x00, BusCycle::fetch(0x8003)),
        (0xA9, BusCycle::read(0x8004)), // LDA #$00
        (0x00, BusCycle::fetch(0x8005)),
        (0x68, BusCycle::read(0x8006)), // PLA
        (0x00, BusCycle::read(0x01FC)),
        (0x00, BusCycle::read(0x01FD)),
        (0x80, BusCycle::fetch(0x8006)),
    ];

    let cpu = script
        .iter()
        .enumerate()
        .fold(booted(), |cpu, (i, &(data, expected))| {
            let (cpu, bus) = cpu.tick(Input::data(data));
            assert_eq!(bus, expected, "tick {i}");
            cpu
        });

    assert_eq!(cpu.a(), 0x80);
    assert_eq!(cpu.sp(), 0xFD);
    assert!(cpu.negative());
    assert!(!cpu.zero());
}
