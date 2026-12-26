use chip::Processor;
use mos6502::{Cpu, Input, Op};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Access {
    R(u16),
    W(u16, u8),
}

use Access::{R, W};

struct Case {
    setup: [u8; 4],                // two immediate loads at $8000
    instr: &'static [u8],          // under test, at $8004
    trace: &'static [Access],      // cycles between its fetch and the next
    loads: Option<fn(&Cpu) -> u8>, // reregister that must end up as $42
}

const OP1: Access = R(0x8005);
const OP2: Access = R(0x8006);

// X = 5, Y = 5
const LOAD: [u8; 4] = [0xA2, 0x05, 0xA0, 0x05];
// value register = $42, index register = 5
const A_X: [u8; 4] = [0xA9, 0x42, 0xA2, 0x05];
const A_Y: [u8; 4] = [0xA9, 0x42, 0xA0, 0x05];
const X_Y: [u8; 4] = [0xA2, 0x42, 0xA0, 0x05];
const Y_X: [u8; 4] = [0xA0, 0x42, 0xA2, 0x05];

const MEMORY: &[(u16, u8)] = &[
    (0x0003, 0x42),
    (0x0010, 0x42),
    (0x0015, 0x42),
    (0x0025, 0x34),
    (0x0026, 0x12), // pointer to $1234
    (0x0030, 0x34),
    (0x0031, 0x12), // pointer to $1234
    (0x0040, 0xFF),
    (0x0041, 0x12), // pointer to $12FF
    (0x1234, 0x42),
    (0x1239, 0x42),
    (0x1304, 0x42),
];

/// The test board: a flat 64K ram answering the CPU's bus cycles.
fn check(case: &Case) {
    let name = format!("{:02X?}", case.instr);
    let mut ram = vec![0u8; 0x1_0000];
    for &(addr, value) in MEMORY {
        ram[usize::from(addr)] = value;
    }
    ram[0x8000..0x8004].copy_from_slice(&case.setup);
    ram[0x8004..0x8004 + case.instr.len()].copy_from_slice(case.instr);
    ram[0xFFFD] = 0x80;

    let end = 0x8004 + case.instr.len() as u16;
    let mut cpu = Cpu::reset();
    let mut input = Input::default();
    let mut trace = Vec::new();
    let mut recording = false;

    for _ in 0..50 {
        let (next, cycle) = cpu.tick(input);
        cpu = next;

        if cycle.sync && cycle.addr == end {
            assert_eq!(trace, case.trace, "bus trace for {name}");
            if let Some(register) = case.loads {
                assert_eq!(register(&cpu), 0x42, "register for {name}");
            }
            return;
        }

        let access = match cycle.op {
            Op::Read => {
                input = Input::data(ram[usize::from(cycle.addr)]);
                R(cycle.addr)
            }
            Op::Write(value) => {
                ram[usize::from(cycle.addr)] = value;
                input = Input::default();
                W(cycle.addr, value)
            }
        };

        if recording {
            trace.push(access);
        }
        recording |= cycle.sync && cycle.addr == 0x8004;
    }

    panic!("{name} never fetch the enxt opcde at {end:#06x}");
}

#[test]
fn immediate() {
    for case in [
        Case {
            setup: LOAD,
            instr: &[0xA9, 0x42],
            trace: &[OP1],
            loads: Some(Cpu::a),
        },
        Case {
            setup: LOAD,
            instr: &[0xA2, 0x42],
            trace: &[OP1],
            loads: Some(Cpu::x),
        },
        Case {
            setup: LOAD,
            instr: &[0xA0, 0x42],
            trace: &[OP1],
            loads: Some(Cpu::y),
        },
    ] {
        check(&case);
    }
}

#[test]
fn zero_page() {
    for case in [
        Case {
            setup: LOAD,
            instr: &[0xA5, 0x10],
            trace: &[OP1, R(0x0010)],
            loads: Some(Cpu::a),
        },
        Case {
            setup: LOAD,
            instr: &[0xA6, 0x10],
            trace: &[OP1, R(0x0010)],
            loads: Some(Cpu::x),
        },
        Case {
            setup: LOAD,
            instr: &[0xA4, 0x10],
            trace: &[OP1, R(0x0010)],
            loads: Some(Cpu::y),
        },
        Case {
            setup: A_X,
            instr: &[0x85, 0x10],
            trace: &[OP1, W(0x0010, 0x42)],
            loads: None,
        },
        Case {
            setup: X_Y,
            instr: &[0x86, 0x10],
            trace: &[OP1, W(0x0010, 0x42)],
            loads: None,
        },
        Case {
            setup: Y_X,
            instr: &[0x84, 0x10],
            trace: &[OP1, W(0x0010, 0x42)],
            loads: None,
        },
    ] {
        check(&case);
    }
}

#[test]
#[ignore]
fn zero_page_x() {
    for case in [
        Case {
            setup: LOAD,
            instr: &[0x85, 0x10],
            trace: &[OP1, R(0x0010), R(0x0015)],
            loads: Some(Cpu::a),
        },
        Case {
            setup: LOAD,
            instr: &[0x84, 0x10],
            trace: &[OP1, R(0x0010), R(0x0015)],
            loads: Some(Cpu::y),
        },
        Case {
            setup: LOAD,
            instr: &[0x95, 0x10],
            trace: &[OP1, R(0x0010), W(0x0015, 0x42)],
            loads: None,
        },
        Case {
            setup: LOAD,
            instr: &[0x94, 0x10],
            trace: &[OP1, R(0x0010), W(0x0015, 0x42)],
            loads: None,
        },
        // wraps inside page zero: $FE + 5 = $03
        Case {
            setup: LOAD,
            instr: &[0x85, 0xFE],
            trace: &[OP1, R(0x00FE), R(0x0003)],
            loads: Some(Cpu::a),
        },
    ] {
        check(&case);
    }
}

#[test]
#[ignore = "not built yet"]
fn zero_page_y() {
    for case in [
        Case {
            setup: LOAD,
            instr: &[0x86, 0x10],
            trace: &[OP1, R(0x0010), R(0x0015)],
            loads: Some(Cpu::x),
        },
        Case {
            setup: X_Y,
            instr: &[0x96, 0x10],
            trace: &[OP1, R(0x0010), W(0x0015, 0x42)],
            loads: None,
        },
    ] {
        check(&case);
    }
}

#[test]
#[ignore = "not built yet"]
fn absolute() {
    for case in [
        Case {
            setup: LOAD,
            instr: &[0xAD, 0x34, 0x12],
            trace: &[OP1, OP2, R(0x1234)],
            loads: Some(Cpu::a),
        },
        Case {
            setup: LOAD,
            instr: &[0xAE, 0x34, 0x12],
            trace: &[OP1, OP2, R(0x1234)],
            loads: Some(Cpu::x),
        },
        Case {
            setup: LOAD,
            instr: &[0xAC, 0x34, 0x12],
            trace: &[OP1, OP2, R(0x1234)],
            loads: Some(Cpu::y),
        },
        Case {
            setup: A_X,
            instr: &[0x8D, 0x34, 0x12],
            trace: &[OP1, OP2, W(0x1234, 0x42)],
            loads: None,
        },
        Case {
            setup: X_Y,
            instr: &[0x8E, 0x34, 0x12],
            trace: &[OP1, OP2, W(0x1234, 0x42)],
            loads: None,
        },
        Case {
            setup: Y_X,
            instr: &[0x8C, 0x34, 0x12],
            trace: &[OP1, OP2, W(0x1234, 0x42)],
            loads: None,
        },
    ] {
        check(&case);
    }
}
#[test]
#[ignore = "not built yet"]
fn absolute_x() {
    for case in [
        Case {
            setup: LOAD,
            instr: &[0xBD, 0x34, 0x12],
            trace: &[OP1, OP2, R(0x1239)],
            loads: Some(Cpu::a),
        },
        Case {
            setup: LOAD,
            instr: &[0xBC, 0x34, 0x12],
            trace: &[OP1, OP2, R(0x1239)],
            loads: Some(Cpu::y),
        },
        // page crossed: one extra read at the not-yet-fixed address
        Case {
            setup: LOAD,
            instr: &[0xBD, 0xFF, 0x12],
            trace: &[OP1, OP2, R(0x1204), R(0x1304)],
            loads: Some(Cpu::a),
        },
        // stores always spend that cycle
        Case {
            setup: A_X,
            instr: &[0x9D, 0x34, 0x12],
            trace: &[OP1, OP2, R(0x1239), W(0x1239, 0x42)],
            loads: None,
        },
        Case {
            setup: A_X,
            instr: &[0x9D, 0xFF, 0x12],
            trace: &[OP1, OP2, R(0x1204), W(0x1304, 0x42)],
            loads: None,
        },
    ] {
        check(&case);
    }
}

#[test]
#[ignore = "not built yet"]
fn absolute_y() {
    for case in [
        Case {
            setup: LOAD,
            instr: &[0xB9, 0x34, 0x12],
            trace: &[OP1, OP2, R(0x1239)],
            loads: Some(Cpu::a),
        },
        Case {
            setup: LOAD,
            instr: &[0xBE, 0x34, 0x12],
            trace: &[OP1, OP2, R(0x1239)],
            loads: Some(Cpu::x),
        },
        Case {
            setup: LOAD,
            instr: &[0xB9, 0xFF, 0x12],
            trace: &[OP1, OP2, R(0x1204), R(0x1304)],
            loads: Some(Cpu::a),
        },
        Case {
            setup: A_Y,
            instr: &[0x99, 0x34, 0x12],
            trace: &[OP1, OP2, R(0x1239), W(0x1239, 0x42)],
            loads: None,
        },
    ] {
        check(&case);
    }
}

#[test]
#[ignore = "not built yet"]
fn indexed_indirect_x() {
    for case in [
        Case {
            setup: LOAD,
            instr: &[0xA1, 0x20],
            trace: &[OP1, R(0x0020), R(0x0025), R(0x0026), R(0x1234)],
            loads: Some(Cpu::a),
        },
        Case {
            setup: A_X,
            instr: &[0x81, 0x20],
            trace: &[OP1, R(0x0020), R(0x0025), R(0x0026), W(0x1234, 0x42)],
            loads: None,
        },
    ] {
        check(&case);
    }
}

#[test]
#[ignore = "not built yet"]
fn indirect_indexed_y() {
    for case in [
        Case {
            setup: LOAD,
            instr: &[0xB1, 0x30],
            trace: &[OP1, R(0x0030), R(0x0031), R(0x1239)],
            loads: Some(Cpu::a),
        },
        Case {
            setup: LOAD,
            instr: &[0xB1, 0x40],
            trace: &[OP1, R(0x0040), R(0x0041), R(0x1204), R(0x1304)],
            loads: Some(Cpu::a),
        },
        Case {
            setup: A_Y,
            instr: &[0x91, 0x30],
            trace: &[OP1, R(0x0030), R(0x0031), R(0x1239), W(0x1239, 0x42)],
            loads: None,
        },
    ] {
        check(&case);
    }
}
