mod alu;
mod status;

use crate::decode::{Flag, Instruction, Mode, OPCODES, Operation};
use crate::pins::{BusCycle, Input};

use chip::Processor;
use status::Status;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    ResetLo,
    ResetHi,
    LoadVector { lo: u8 },
    Decode,
    Execute { ir: Instruction, t: u8, latch: u16 }, // the Instruction Register
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cpu {
    a: u8,
    x: u8,
    y: u8,
    s: u8,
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
            s: 0xFD,
            p: Status::default().with_interrupt_disable(true),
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

    pub const fn carry(&self) -> bool {
        self.p.carry()
    }

    pub const fn overflow(&self) -> bool {
        self.p.overflow()
    }

    pub const fn decimal(&self) -> bool {
        self.p.decimal()
    }

    pub const fn interrupt_disable(&self) -> bool {
        self.p.interrupt_disable()
    }

    pub const fn sp(&self) -> u8 {
        self.s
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
            step: Step::Execute { ir, t: 1, latch: 0 },
            ..self
        };
        match ir.mode {
            Mode::Immediate
            | Mode::Implied
            | Mode::ZeroPage
            | Mode::ZeroPageX
            | Mode::ZeroPageY
            | Mode::Absolute
            | Mode::AbsoluteX
            | Mode::AbsoluteY
            | Mode::IndirectX
            | Mode::Relative
            | Mode::IndirectY => (next, BusCycle::read(next.pc)),
        }
    }

    fn execute(self, ir: Instruction, t: u8, latch: u16, data: u8) -> (Self, BusCycle) {
        match (ir.mode, t) {
            (Mode::Implied, 1) => self.apply(ir.op, data).fetch_opcode(),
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
                        step: Step::Execute { ir, t: 2, latch: 0 },
                        ..self
                    },
                    cycle,
                )
            }
            (Mode::ZeroPageX | Mode::ZeroPageY | Mode::IndirectX | Mode::IndirectY, 1) => (
                Self {
                    pc: self.pc.wrapping_add(1),
                    step: Step::Execute {
                        ir,
                        t: 2,
                        latch: u16::from(data),
                    },
                    ..self
                },
                BusCycle::read(u16::from(data)),
            ),
            (Mode::Absolute, 2) if ir.op == Operation::Jmp => {
                let pc = u16::from_le_bytes([latch as u8, data]);
                Self { pc, ..self }.fetch_opcode()
            }
            (Mode::Absolute | Mode::AbsoluteX | Mode::AbsoluteY, 1) => {
                let next = Self {
                    pc: self.pc.wrapping_add(1),
                    step: Step::Execute {
                        ir,
                        t: 2,
                        latch: u16::from(data),
                    },
                    ..self
                };
                (next, BusCycle::read(next.pc))
            }
            (Mode::Absolute, 2) => {
                let addr = u16::from_le_bytes([latch as u8, data]);
                let step = Step::Execute {
                    ir,
                    t: 3,
                    latch: addr,
                };
                (
                    Self {
                        pc: self.pc.wrapping_add(1),
                        step,
                        ..self
                    },
                    self.access(ir.op, addr),
                )
            }
            (Mode::AbsoluteX | Mode::AbsoluteY, 3) | (Mode::IndirectY, 4) => (
                Self {
                    step: Step::Execute {
                        ir,
                        t: t + 1,
                        latch,
                    },
                    ..self
                },
                self.access(ir.op, latch),
            ),
            (Mode::ZeroPageX | Mode::ZeroPageY, 2) => {
                let addr = u16::from((latch as u8).wrapping_add(self.index(ir.mode)));
                (
                    Self {
                        step: Step::Execute { ir, t: 3, latch },
                        ..self
                    },
                    self.access(ir.op, addr),
                )
            }
            (Mode::AbsoluteX | Mode::AbsoluteY, 2) => {
                let base = u16::from_le_bytes([latch as u8, data]);
                Self {
                    pc: self.pc.wrapping_add(1),
                    ..self
                }
                .indexed(ir, base, 3)
            }
            (Mode::IndirectX, 2) => {
                let ptr = (latch as u8).wrapping_add(self.x);
                let step = Step::Execute {
                    ir,
                    t: 3,
                    latch: u16::from(ptr),
                };
                (Self { step, ..self }, BusCycle::read(u16::from(ptr)))
            }
            (Mode::IndirectY, 2) => {
                let [operand, _] = latch.to_le_bytes();
                let step = Step::Execute {
                    ir,
                    t: 3,
                    latch: u16::from_le_bytes([operand, data]),
                };
                (
                    Self { step, ..self },
                    BusCycle::read(u16::from(operand.wrapping_add(1))),
                )
            }
            (Mode::IndirectY, 3) => {
                let [_, lo] = latch.to_le_bytes();
                let base = u16::from_le_bytes([lo, data]);
                self.indexed(ir, base, 4)
            }
            (Mode::IndirectX, 3) => {
                let [ptr, _] = latch.to_le_bytes();
                let step = Step::Execute {
                    ir,
                    t: 4,
                    latch: u16::from_le_bytes([ptr, data]),
                };
                (
                    Self { step, ..self },
                    BusCycle::read(u16::from(ptr.wrapping_add(1))),
                )
            }
            (Mode::IndirectX, 4) => {
                let [_, lo] = latch.to_le_bytes();
                let addr = u16::from_le_bytes([lo, data]);
                let step = Step::Execute {
                    ir,
                    t: 5,
                    latch: addr,
                };
                (Self { step, ..self }, self.access(ir.op, addr))
            }
            (Mode::Relative, 1) => {
                let next = Self {
                    pc: self.pc.wrapping_add(1),
                    ..self
                };
                match ir.op {
                    Operation::Branch(flag, when) if next.flag(flag) == when => {
                        let step = Step::Execute {
                            ir,
                            t: 2,
                            latch: u16::from(data),
                        };
                        (Self { step, ..next }, BusCycle::read(next.pc))
                    }
                    _ => next.fetch_opcode(),
                }
            }
            (Mode::Relative, 2) => {
                let target = self.pc.wrapping_add_signed(i16::from(latch as u8 as i8));
                let partial = (self.pc & 0xFF00) | (target & 0x00FF);
                let next = Self { pc: target, ..self };
                if partial == target {
                    next.fetch_opcode()
                } else {
                    let step = Step::Execute { ir, t: 3, latch };
                    (Self { step, ..next }, BusCycle::read(partial))
                }
            }
            (Mode::Relative, 3) => self.fetch_opcode(),
            (Mode::ZeroPage, 2)
            | (Mode::ZeroPageX | Mode::ZeroPageY, 3)
            | (Mode::Absolute, 3)
            | (Mode::AbsoluteX | Mode::AbsoluteY, 4)
            | (Mode::IndirectX | Mode::IndirectY, 5) => self.apply(ir.op, data).fetch_opcode(),
            _ => unreachable!("{:?} has no cycle {t}", ir.mode),
        }
    }

    fn apply(self, op: Operation, value: u8) -> Self {
        match op {
            Operation::Dex => self.apply(Operation::Ldx, self.x.wrapping_sub(1)),
            Operation::Inx => self.apply(Operation::Ldx, self.x.wrapping_add(1)),
            Operation::Dey => self.apply(Operation::Ldy, self.y.wrapping_sub(1)),
            Operation::Iny => self.apply(Operation::Ldy, self.y.wrapping_add(1)),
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
            Operation::Clc => Self {
                p: self.p.with_carry(false),
                ..self
            },
            Operation::Sec => Self {
                p: self.p.with_carry(true),
                ..self
            },
            Operation::Adc => {
                let sum = alu::add_binary(self.a, value, self.p.carry());
                Self {
                    a: sum.value,
                    p: self
                        .p
                        .with_nz(sum.value)
                        .with_carry(sum.carry)
                        .with_overflow(sum.overflow),
                    ..self
                }
            }
            Operation::Sed => Self {
                p: self.p.with_decimal(true),
                ..self
            },
            Operation::Cld => Self {
                p: self.p.with_decimal(false),
                ..self
            },
            Operation::Sei => Self {
                p: self.p.with_interrupt_disable(true),
                ..self
            },
            Operation::Cli => Self {
                p: self.p.with_interrupt_disable(false),
                ..self
            },
            Operation::Txs => Self { s: self.x, ..self },
            Operation::Tsx => Self {
                x: self.s,
                p: self.p.with_nz(self.s),
                ..self
            },
            Operation::Cmp => self.compare(self.a, value),
            Operation::Cpx => self.compare(self.x, value),
            Operation::Cpy => self.compare(self.y, value),
            Operation::Sta
            | Operation::Stx
            | Operation::Sty
            | Operation::Jmp
            | Operation::Branch(..) => self,
        }
    }

    fn access(self, op: Operation, addr: u16) -> BusCycle {
        match op {
            Operation::Sta => BusCycle::write(addr, self.a),
            Operation::Stx => BusCycle::write(addr, self.x),
            Operation::Sty => BusCycle::write(addr, self.y),
            Operation::Lda
            | Operation::Ldx
            | Operation::Ldy
            | Operation::Jmp
            | Operation::Clc
            | Operation::Sec
            | Operation::Cld
            | Operation::Cli
            | Operation::Sed
            | Operation::Sei
            | Operation::Tsx
            | Operation::Txs
            | Operation::Adc
            | Operation::Dex
            | Operation::Dey
            | Operation::Inx
            | Operation::Iny
            | Operation::Branch(..)
            | Operation::Cmp
            | Operation::Cpx
            | Operation::Cpy => BusCycle::read(addr),
        }
    }

    const fn index(self, mode: Mode) -> u8 {
        match mode {
            Mode::ZeroPageY | Mode::AbsoluteY | Mode::IndirectX | Mode::IndirectY => self.y,
            _ => self.x,
        }
    }

    fn indexed(self, ir: Instruction, base: u16, fix: u8) -> (Self, BusCycle) {
        let addr = base.wrapping_add(u16::from(self.index(ir.mode)));
        let partial = (base & 0xFF00) | (addr & 0x00FF);
        let (t, cycle) = if partial == addr && !ir.op.is_store() {
            (fix + 1, self.access(ir.op, addr))
        } else {
            (fix, BusCycle::read(partial))
        };
        (
            Self {
                step: Step::Execute { ir, t, latch: addr },
                ..self
            },
            cycle,
        )
    }

    const fn flag(self, flag: Flag) -> bool {
        match flag {
            Flag::Carry => self.p.carry(),
            Flag::Zero => self.p.zero(),
            Flag::Overflow => self.p.overflow(),
            Flag::Negative => self.p.negative(),
        }
    }

    fn compare(self, register: u8, value: u8) -> Self {
        let p = self
            .p
            .with_nz(register.wrapping_sub(value))
            .with_carry(register >= value);
        Self { p, ..self }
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
            Step::Execute { ir, t, latch } => self.execute(ir, t, latch, input.data),
        }
    }
}
