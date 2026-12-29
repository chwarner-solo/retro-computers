mod common;

use chip::{Inspect, Processor};
use mos6502::{Input, Snapshot};

#[test]
fn snapshot_shows_a_latched_nmi() {
    let cpu = common::booted();

    let (cpu, _) = cpu.tick(Input {
        nmi: true,
        ..Input::data(0xEA)
    });
    let snap = cpu.inspect();

    assert!(snap.nmi_line);
    assert!(snap.nmi_pending);
    assert!(!snap.irq_due);
}

#[test]
fn snapshot_shows_the_pc_after_a_nop() {
    let cpu = common::booted();

    let (cpu, _) = cpu.tick(Input::data(0xEA));
    let (cpu, cycle) = cpu.tick(Input::data(0x00));

    assert!(cycle.sync);
    assert_eq!(cpu.inspect().pc, 0x8001);
}

#[test]
fn snapshot_prints_registers_flags_and_interrupts() {
    let snap = Snapshot {
        a: 0x80,
        x: 0x01,
        y: 0xFF,
        s: 0xFD,
        p: 0b1011_0101,
        pc: 0x8001,
        irq_due: false,
        nmi_line: true,
        nmi_pending: true,
        jammed: false,
    };

    assert_eq!(
        snap.to_string(),
        "PC:8001 A:80 X:01 Y:FF S:FD P:N.--.I.C IRQ:0 NMI:1/1"
    );
}
