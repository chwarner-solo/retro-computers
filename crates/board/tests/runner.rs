use std::collections::BTreeSet;

use board::{FlatRam, Machine, Stop, run};

const LOOP: [u8; 4] = [0xE8, 0x4C, 0x00, 0x80]; // INX; JMP $8000

fn machine(program: &[u8]) -> Machine<FlatRam> {
    let mut image = vec![0; 0x1_0000];
    image[0x8000..0x8000 + program.len()].copy_from_slice(program);
    image[0xFFFC..0xFFFE].copy_from_slice(&[0x00, 0x80]);
    Machine::new(FlatRam::new(image))
}

#[test]
fn runs_until_cycle_budget_is_spent() {
    let mut m = machine(&LOOP);
    let breakpoints = BTreeSet::new();

    assert_eq!(run(&mut m, 100, &breakpoints), Stop::Budget);
}

#[test]
fn stops_when_the_cpu_jams() {
    let mut m = machine(&[0x02]);
    let breakpoints = BTreeSet::new();

    assert_eq!(run(&mut m, 100, &breakpoints), Stop::Halted);
}

#[test]
fn stops_at_a_breakpoint_fetch() {
    let mut m = machine(&LOOP);
    let breakpoints = BTreeSet::from([0x8001]);

    assert_eq!(run(&mut m, 100, &breakpoints), Stop::Breakpoint(0x8001));
}
