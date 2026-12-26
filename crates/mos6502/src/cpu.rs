mod status;

use chip::Processor;
use status::Status;

use crate::decode::{Instruction, Mode, OPCODES, Operation};
use crate::pins::{BusCycle, Input};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    ResetLo,
    ResetHi,
    LoadVector { lo: u8 },
    Decode,
    Execute { ir: Instruction, t: u8 }, // the Instruction Register
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cpu {
    a: u8,
    x: u8,
    y: u8,
    p: Status,
    pc: u16,
    step: Step,
}

impl Cpu {
    pub fn reset() -> Self {
        Self {
            a: 0,
            x: 0,
            y: 0,
            p: Status::default(),
            pc: 0,
            step: Step::ResetLo,
        }
    }

    pub const fn a(&self) -> u8 {
        self.a
    }
    pub const fn x(&self) -> u8 {
        self.x
    }

    pub const fn y(&self) -> u8 {
        self.y
    }
    pub const fn zero(&self) -> bool {
        self.p.zero()
    }

    pub const fn negative(&self) -> bool {
        self.p.negative()
    }

    fn fetch_opcode(self) -> (Self, BusCycle) {
        (
            Self {
                step: Step::Decode,
                ..self
            },
            BusCycle::fetch(self.pc),
        )
    }

    fn decode(self, opcode: u8) -> (Self, BusCycle) {
        let Some(ir) = OPCODES[opcode as usize] else {
            todo!("opcode {opcode:#04x}")
        };
        let next = Self {
            pc: self.pc.wrapping_add(1),
            step: Step::Execute { ir, t: 1 },
            ..self
        };
        match ir.mode {
            Mode::Immediate | Mode::ZeroPage => (next, BusCycle::read(next.pc)),
        }
    }

    fn execute(self, ir: Instruction, t: u8, data: u8) -> (Self, BusCycle) {
        match (ir.mode, t) {
            (Mode::Immediate, 1) => {
                let pc = self.pc.wrapping_add(1);
                Self { pc, ..self }.apply(ir.op, data).fetch_opcode()
            }
            (Mode::ZeroPage, 1) => {
                let addr = u16::from(data);
                let cycle = self.access(ir.op, addr);

                (
                    Self {
                        pc: self.pc.wrapping_add(1),
                        step: Step::Execute { ir, t: 2 },
                        ..self
                    },
                    cycle,
                )
            }
            (Mode::ZeroPage, 2) => self.apply(ir.op, data).fetch_opcode(),
            _ => unreachable!("{:?} has no cycle {t}", ir.mode),
        }
    }

    fn apply(self, op: Operation, value: u8) -> Self {
        match op {
            Operation::Lda => Self {
                a: value,
                p: self.p.with_nz(value),
                ..self
            },
            Operation::Ldx => Self {
                x: value,
                p: self.p.with_nz(value),
                ..self
            },
            Operation::Ldy => Self {
                y: value,
                p: self.p.with_nz(value),
                ..self
            },
            Operation::Sta | Operation::Stx | Operation::Sty => self,
        }
    }

    fn access(self, op: Operation, addr: u16) -> BusCycle {
        match op {
            Operation::Sta => BusCycle::write(addr, self.a),
            Operation::Stx => BusCycle::write(addr, self.x),
            Operation::Sty => BusCycle::write(addr, self.y),
            Operation::Lda | Operation::Ldx | Operation::Ldy => BusCycle::read(addr),
        }
    }
}

impl Processor for Cpu {
    type Input = Input;
    type Output = BusCycle;

    fn tick(self, input: Input) -> (Self, BusCycle) {
        match self.step {
            Step::ResetLo => (
                Self {
                    step: Step::ResetHi,
                    ..self
                },
                BusCycle::read(0xFFFC),
            ),
            Step::ResetHi => (
                Self {
                    step: Step::LoadVector { lo: input.data },
                    ..self
                },
                BusCycle::read(0xFFFD),
            ),
            Step::LoadVector { lo } => {
                let pc = u16::from_le_bytes([lo, input.data]);
                Self { pc, ..self }.fetch_opcode()
            }
            Step::Decode => self.decode(input.data),
            Step::Execute { ir, t } => self.execute(ir, t, input.data),
        }
    }
}
