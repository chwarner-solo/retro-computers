mod common;
use chip::Processor;
use common::booted;
use mos6502::{BusCycle, Input};

#[test]
fn irq_waits_one_instruction_after_cli_then_enters_the_handler() {
    let script = [
        (0x58, BusCycle::read(0x8001)), // CLI
        (0x00, BusCycle::fetch(0x8001)),
        (0xEA, BusCycle::read(0x8002)), // NOP still runs
        (0x00, BusCycle::fetch(0x8002)),
        (0xEA, BusCycle::read(0x8002)), // opcode ignored, PC held
        (0x00, BusCycle::write(0x01FD, 0x80)),
        (0x00, BusCycle::write(0x01FC, 0x02)),
        (0x00, BusCycle::write(0x01FB, 0x20)), // B clear
        (0x00, BusCycle::read(0xFFFE)),
        (0x34, BusCycle::read(0xFFFF)),
        (0x12, BusCycle::fetch(0x1234)),
    ];

    script
        .iter()
        .enumerate()
        .fold(booted(), |cpu, (i, &(data, expected))| {
            let input = Input {
                irq: true,
                ..Input::data(data)
            };
            let (cpu, bus) = cpu.tick(input);
            assert_eq!(bus, expected, "tick {i}");
            cpu
        });
}

#[test]
fn nmi_ignores_the_i_flag_and_fires_once_per_edge() {
    let script = [
        (0xEA, BusCycle::read(0x8001)), // NOP, with I still set from reset
        (0x00, BusCycle::fetch(0x8001)),
        (0xEA, BusCycle::read(0x8001)), // NMI takes over
        (0x00, BusCycle::write(0x01FD, 0x80)),
        (0x00, BusCycle::write(0x01FC, 0x01)),
        (0x00, BusCycle::write(0x01FB, 0x24)),
        (0x00, BusCycle::read(0xFFFA)),
        (0x34, BusCycle::read(0xFFFB)),
        (0x12, BusCycle::fetch(0x1234)),
        (0xEA, BusCycle::read(0x1235)),  // line still asserted
        (0x00, BusCycle::fetch(0x1235)), // no second NMI
    ];

    script
        .iter()
        .enumerate()
        .fold(booted(), |cpu, (i, &(data, expected))| {
            let input = Input {
                nmi: true,
                ..Input::data(data)
            };
            let (cpu, bus) = cpu.tick(input);
            assert_eq!(bus, expected, "tick {i}");
            cpu
        });
}
