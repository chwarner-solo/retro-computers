mod common;
use chip::Processor;
use common::booted;
use mos6502::{BusCycle, Cpu, Input};

fn trace(script: &[(u8, BusCycle)]) -> Cpu {
    script
        .iter()
        .enumerate()
        .fold(booted(), |cpu, (i, &(data, expected))| {
            let (cpu, bus) = cpu.tick(Input::data(data));
            assert_eq!(bus, expected, "tick {i}");
            cpu
        })
}

#[test]
fn asl_zero_page_writes_the_old_value_then_the_new() {
    let cpu = trace(&[
        (0x06, BusCycle::read(0x8001)),
        (0x10, BusCycle::read(0x0010)),
        (0x81, BusCycle::write(0x0010, 0x81)),
        (0x00, BusCycle::write(0x0010, 0x02)),
        (0x00, BusCycle::fetch(0x8002)),
    ]);
    assert!(cpu.carry());
}

#[test]
fn inc_absolute_x_always_takes_the_fix_up_cycle() {
    let cpu = trace(&[
        (0xFE, BusCycle::read(0x8001)),
        (0x00, BusCycle::read(0x8002)),
        (0x02, BusCycle::read(0x0200)), // fix-up, even without a page cross
        (0x00, BusCycle::read(0x0200)),
        (0x7F, BusCycle::write(0x0200, 0x7F)),
        (0x00, BusCycle::write(0x0200, 0x80)),
        (0x00, BusCycle::fetch(0x8003)),
    ]);
    assert!(cpu.negative());
}
