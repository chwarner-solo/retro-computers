mod common;
use common::booted;

use chip::Processor;
use mos6502::{Cpu, Input};

#[test]
fn transfers_copy_the_register_and_set_flags() {
    // (load source, transfer, destination)
    let cases: [(u8, u8, fn(&Cpu) -> u8); 4] = [
        (0xA9, 0xAA, Cpu::x), // TAX
        (0xA9, 0xA8, Cpu::y), // TAY
        (0xA2, 0x8A, Cpu::a), // TXA
        (0xA0, 0x98, Cpu::a), // TYA
    ];

    for (load, transfer, destination) in cases {
        let cpu = [load, 0x80, transfer, 0x00]
            .iter()
            .fold(booted(), |cpu, &b| cpu.tick(Input::data(b)).0);

        assert_eq!(destination(&cpu), 0x80, "{transfer:#04x}");
        assert!(cpu.negative(), "{transfer:#04x}");
        assert!(!cpu.zero(), "{transfer:#04x}");
    }
}
