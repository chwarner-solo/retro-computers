mod common;
use chip::Processor;
use common::booted;
use mos6502::{BusCycle, Input};

#[test]
fn an_undefined_opcode_jams_the_cpu_and_ignores_interrupts() {
    let (mut cpu, mut bus) = booted().tick(Input::data(0x02));

    for _ in 0..8 {
        assert_eq!(bus, BusCycle::read(0xFFFF));
        (cpu, bus) = cpu.tick(Input {
            irq: true,
            nmi: true,
            ..Input::data(0xEA)
        });
    }

    assert_eq!(cpu.jammed(), Some(0x02));
}
