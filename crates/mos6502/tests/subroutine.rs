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

#[test]
fn rts_returns_to_the_instruction_after_the_jsr() {
    let script = [
        (0x20, BusCycle::read(0x8001)), // JSR $1234
        (0x34, BusCycle::read(0x01FD)),
        (0x00, BusCycle::write(0x01FD, 0x80)),
        (0x00, BusCycle::write(0x01FC, 0x02)),
        (0x00, BusCycle::read(0x8002)),
        (0x12, BusCycle::fetch(0x1234)),
        (0x60, BusCycle::read(0x1235)), // RTS
        (0x00, BusCycle::read(0x01FB)),
        (0x00, BusCycle::read(0x01FC)),
        (0x02, BusCycle::read(0x01FD)),
        (0x80, BusCycle::read(0x8002)),
        (0x00, BusCycle::fetch(0x8003)),
    ];

    let cpu = script
        .iter()
        .enumerate()
        .fold(booted(), |cpu, (i, &(data, expected))| {
            let (cpu, bus) = cpu.tick(Input::data(data));
            assert_eq!(bus, expected, "tick {i}");
            cpu
        });

    assert_eq!(cpu.sp(), 0xFD);
}

#[test]
fn brk_pushes_pc_and_flags_then_takes_the_irq_vector() {
    let script = [
        (0x58, BusCycle::read(0x8001)), // CLI, so we can see BRK set I
        (0x00, BusCycle::fetch(0x8001)),
        (0x00, BusCycle::read(0x8002)), // BRK
        (0x00, BusCycle::write(0x01FD, 0x80)),
        (0x00, BusCycle::write(0x01FC, 0x03)),
        (0x00, BusCycle::write(0x01FB, 0x30)),
        (0x00, BusCycle::read(0xFFFE)),
        (0x34, BusCycle::read(0xFFFF)),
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

    assert!(cpu.interrupt_disable());
    assert_eq!(cpu.sp(), 0xFA);
}

#[test]
fn rti_restores_the_flags_and_the_exact_pc() {
    let script = [
        (0x58, BusCycle::read(0x8001)), // CLI
        (0x00, BusCycle::fetch(0x8001)),
        (0x00, BusCycle::read(0x8002)), // BRK
        (0x00, BusCycle::write(0x01FD, 0x80)),
        (0x00, BusCycle::write(0x01FC, 0x03)),
        (0x00, BusCycle::write(0x01FB, 0x30)),
        (0x00, BusCycle::read(0xFFFE)),
        (0x34, BusCycle::read(0xFFFF)),
        (0x12, BusCycle::fetch(0x1234)),
        (0x40, BusCycle::read(0x1235)), // RTI
        (0x00, BusCycle::read(0x01FA)),
        (0x00, BusCycle::read(0x01FB)),
        (0x30, BusCycle::read(0x01FC)),
        (0x03, BusCycle::read(0x01FD)),
        (0x80, BusCycle::fetch(0x8003)),
    ];

    let cpu = script
        .iter()
        .enumerate()
        .fold(booted(), |cpu, (i, &(data, expected))| {
            let (cpu, bus) = cpu.tick(Input::data(data));
            assert_eq!(bus, expected, "tick {i}");
            cpu
        });

    assert!(!cpu.interrupt_disable()); // BRK set it, RTI put it back
    assert_eq!(cpu.sp(), 0xFD);
}
