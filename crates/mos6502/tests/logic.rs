mod common;
use common::booted;

use chip::Processor;
use mos6502::{Cpu, Input};

#[test]
fn bit_takes_n_and_v_from_memory_and_z_from_the_and() {
    // a, memory, (zero, negative, overflow)
    let cases = [
        (0x01, 0xC0, (true, true, true)),
        (0xFF, 0x40, (false, false, true)),
        (0x80, 0x80, (false, true, false)),
        (0x0F, 0x01, (false, false, false)),
    ];

    for (a, m, expected) in cases {
        // LDA #a, BIT $10, value at $10
        let cpu = [0xA9, a, 0x24, 0x10, m]
            .iter()
            .fold(booted(), |cpu, &b| cpu.tick(Input::data(b)).0);

        assert_eq!(
            (cpu.zero(), cpu.negative(), cpu.overflow()),
            expected,
            "{a:#04x} {m:#04x}"
        );
        assert_eq!(cpu.a(), a);
    }
}
