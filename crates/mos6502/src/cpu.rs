mod alu;
pub mod inspect;
mod status;

use crate::decode::{AluOp, Flag, Instruction, Mode, OPCODES, Operation, Reg, Source, StackOp};
use crate::pins::{BusCycle, Input};

use chip::Processor;
use status::Status;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    ResetLo,
    ResetHi,
    LoadVector { lo: u8 },
    Decode { interrupt: Option<Source> },
    Execute { ir: Instruction, t: u8, latch: u16 }, // the Instruction Register
    ModifyWrite { op: AluOp, addr: u16, value: u8 },
    Finish,
    Jammed { opcode: u8 },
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
    irq_due: bool,
    nmi_pending: bool,
    nmi_line: bool,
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
            irq_due: false,
            nmi_pending: false,
            nmi_line: false,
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

    pub const fn jammed(&self) -> Option<u8> {
        match self.step {
            Step::Jammed { opcode } => Some(opcode),
            _ => None,
        }
    }

    const fn stack_addr(self) -> u16 {
        0x100 | self.s as u16
    }

    fn fetch_opcode(self) -> (Self, BusCycle) {
        (
            Self {
                step: Step::Decode {
                    interrupt: if self.nmi_pending {
                        Some(Source::Nmi)
                    } else {
                        self.irq_due.then_some(Source::Irq)
                    },
                },
                ..self
            },
            BusCycle::fetch(self.pc),
        )
    }

    fn decode(self, opcode: u8) -> (Self, BusCycle) {
        let Some(ir) = OPCODES[opcode as usize] else {
            let step = Step::Jammed { opcode };
            return (Self { step, ..self }, BusCycle::read(0xFFFF));
        };
        let next = Self {
            pc: self.pc.wrapping_add(1),
            step: Step::Execute { ir, t: 1, latch: 0 },
            ..self
        };

        (next, BusCycle::read(next.pc))
    }

    fn execute(self, ir: Instruction, t: u8, latch: u16, data: u8) -> (Self, BusCycle) {
        match (ir.mode, t) {
            (Mode::Implied, 1) => self.apply(ir.op, data).fetch_opcode(),
            (Mode::Stack, _) => match ir.op {
                Operation::Stack(op) => self.stack(ir, op, t, latch, data),
                _ => unreachable!("{:?} is not a stack operation", ir.op),
            },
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
                        step: Step::Execute {
                            ir,
                            t: 2,
                            latch: addr,
                        },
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
            (Mode::Absolute | Mode::AbsoluteX | Mode::AbsoluteY | Mode::Indirect, 1) => {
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
                        step: Step::Execute {
                            ir,
                            t: 3,
                            latch: addr,
                        },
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
            (Mode::Indirect, 2) => {
                let pointer = u16::from_le_bytes([latch as u8, data]);
                let step = Step::Execute {
                    ir,
                    t: 3,
                    latch: pointer,
                };
                (Self { step, ..self }, BusCycle::read(pointer))
            }
            (Mode::Indirect, 3) => {
                let [lo, hi] = latch.to_le_bytes();
                let high_addr = u16::from_le_bytes([lo.wrapping_add(1), hi]);
                let step = Step::Execute {
                    ir,
                    t: 4,
                    latch: u16::from(data),
                };
                (Self { step, ..self }, BusCycle::read(high_addr))
            }
            (Mode::Indirect, 4) => {
                let pc = u16::from_le_bytes([latch as u8, data]);
                Self { pc, ..self }.fetch_opcode()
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
                    Operation::Branch(flag, when) if next.p.is_set(flag) == when => {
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
            | (Mode::IndirectX | Mode::IndirectY, 5) => match ir.op {
                Operation::Modify(op) => {
                    let step = Step::ModifyWrite {
                        op,
                        addr: latch,
                        value: data,
                    };
                    (Self { step, ..self }, BusCycle::write(latch, data))
                }
                _ => self.apply(ir.op, data).fetch_opcode(),
            },
            _ => unreachable!("{:?} has no cycle {t}", ir.mode),
        }
    }

    fn apply(self, op: Operation, value: u8) -> Self {
        match op {
            Operation::Increment(reg) => self.load(reg, self.reg(reg).wrapping_add(1)),
            Operation::Decrement(reg) => self.load(reg, self.reg(reg).wrapping_sub(1)),
            Operation::Load(reg) => self.load(reg, value),
            Operation::SetFlag(flag, on) => Self {
                p: self.p.with(flag, on),
                ..self
            },
            Operation::Transfer(from, Reg::S) => self.with_reg(Reg::S, self.reg(from)),
            Operation::Transfer(from, to) => self.load(to, self.reg(from)),
            Operation::Alu(op) => {
                let (a, p) = alu::evaluate(op, self.a, value, self.p);
                Self { a, p, ..self }
            }
            Operation::Accumulator(op) => {
                let (a, p) = alu::evaluate(op, self.a, self.a, self.p);
                Self { a, p, ..self }
            }
            Operation::Compare(reg) => self.compare(self.reg(reg), value),
            Operation::Nop
            | Operation::Store(_)
            | Operation::Jmp
            | Operation::Branch(..)
            | Operation::Stack(..)
            | Operation::Modify(..) => self,
        }
    }

    fn access(self, op: Operation, addr: u16) -> BusCycle {
        match op {
            Operation::Store(reg) => BusCycle::write(addr, self.reg(reg)),
            _ => BusCycle::read(addr),
        }
    }

    const fn index(self, mode: Mode) -> u8 {
        match mode {
            Mode::ZeroPageY | Mode::AbsoluteY | Mode::IndirectY => self.y,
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

    fn compare(self, register: u8, value: u8) -> Self {
        let p = self
            .p
            .with_nz(register.wrapping_sub(value))
            .with_carry(register >= value);
        Self { p, ..self }
    }

    const fn reg(self, reg: Reg) -> u8 {
        match reg {
            Reg::A => self.a,
            Reg::X => self.x,
            Reg::Y => self.y,
            Reg::S => self.s,
            Reg::P => self.p.pushed(),
        }
    }

    fn with_reg(self, reg: Reg, value: u8) -> Self {
        match reg {
            Reg::A => Self { a: value, ..self },
            Reg::X => Self { x: value, ..self },
            Reg::Y => Self { y: value, ..self },
            Reg::S => Self { s: value, ..self },
            Reg::P => Self {
                p: Status::pulled(value),
                ..self
            },
        }
    }

    fn load(self, reg: Reg, value: u8) -> Self {
        Self {
            p: self.p.with_nz(value),
            ..self.with_reg(reg, value)
        }
    }

    fn stack(self, ir: Instruction, op: StackOp, t: u8, latch: u16, data: u8) -> (Self, BusCycle) {
        let at = |cpu: Self, t| Self {
            step: Step::Execute { ir, t, latch },
            ..cpu
        };

        match (op, t) {
            (StackOp::Push(reg), 1) => {
                let next = Self {
                    s: self.s.wrapping_sub(1),
                    ..self
                };
                (
                    at(next, 2),
                    BusCycle::write(self.stack_addr(), self.reg(reg)),
                )
            }
            (StackOp::Pull(_), 1) => (at(self, 2), BusCycle::read(self.stack_addr())),
            (StackOp::Pull(_), 2) => {
                let next = Self {
                    s: self.s.wrapping_add(1),
                    ..self
                };
                (at(next, 3), BusCycle::read(next.stack_addr()))
            }
            (StackOp::Push(_), 2) => self.fetch_opcode(),
            (StackOp::Pull(Reg::P), 3) => self.with_reg(Reg::P, data).fetch_opcode(),
            (StackOp::Pull(reg), 3) => self.load(reg, data).fetch_opcode(),
            (StackOp::Call, 1) => {
                let next = Self {
                    pc: self.pc.wrapping_add(1),
                    step: Step::Execute {
                        ir,
                        t: 2,
                        latch: u16::from(data),
                    },
                    ..self
                };
                (next, BusCycle::read(self.stack_addr()))
            }
            (StackOp::Call, 2 | 3) => {
                let [lo, hi] = self.pc.to_le_bytes();
                let byte = if t == 2 { hi } else { lo };
                let next = Self {
                    s: self.s.wrapping_sub(1),
                    ..self
                };
                (at(next, t + 1), BusCycle::write(self.stack_addr(), byte))
            }
            (StackOp::Call, 4) => (at(self, 5), BusCycle::read(self.pc)),
            (StackOp::Call, 5) => {
                let pc = u16::from_le_bytes([latch as u8, data]);
                Self { pc, ..self }.fetch_opcode()
            }
            (StackOp::Return | StackOp::Rti, 1) => (at(self, 2), BusCycle::read(self.stack_addr())),
            (StackOp::Return | StackOp::Rti, 2) => {
                let next = Self {
                    s: self.s.wrapping_add(1),
                    ..self
                };
                (at(next, 3), BusCycle::read(next.stack_addr()))
            }
            (StackOp::Return, 3) => {
                let next = Self {
                    s: self.s.wrapping_add(1),
                    step: Step::Execute {
                        ir,
                        t: 4,
                        latch: u16::from(data),
                    },
                    ..self
                };
                (next, BusCycle::read(next.stack_addr()))
            }
            (StackOp::Return, 4) => {
                let pc = u16::from_le_bytes([latch as u8, data]);
                (at(Self { pc, ..self }, 5), BusCycle::read(pc))
            }
            (StackOp::Return, 5) => {
                let pc = self.pc.wrapping_add(1);
                Self { pc, ..self }.fetch_opcode()
            }
            (StackOp::Interrupt(source), 1..=3) => {
                let pc = if t == 1 && source == Source::Brk {
                    self.pc.wrapping_add(1)
                } else {
                    self.pc
                };
                let [lo, hi] = pc.to_le_bytes();
                let byte = match t {
                    1 => hi,
                    2 => lo,
                    _ if source == Source::Brk => self.p.pushed(),
                    _ => self.p.pushed() & !0x10, // B clear for a hardware interrupt
                };
                let next = Self {
                    pc,
                    s: self.s.wrapping_sub(1),
                    ..self
                };
                (at(next, t + 1), BusCycle::write(self.stack_addr(), byte))
            }
            (StackOp::Interrupt(source), 4) => (at(self, 5), BusCycle::read(Cpu::vector(source))),
            (StackOp::Interrupt(source), 5) => {
                let next = Self {
                    p: self.p.with(Flag::InterruptDisable, true),
                    step: Step::Execute {
                        ir,
                        t: 6,
                        latch: u16::from(data),
                    },
                    ..self
                };
                (next, BusCycle::read(Cpu::vector(source) + 1))
            }
            (StackOp::Interrupt(_), 6) => {
                let pc = u16::from_le_bytes([latch as u8, data]);
                Self { pc, ..self }.fetch_opcode()
            }
            (StackOp::Rti, 3) => {
                let next = Self {
                    p: Status::pulled(data),
                    s: self.s.wrapping_add(1),
                    ..self
                };
                (at(next, 4), BusCycle::read(next.stack_addr()))
            }
            (StackOp::Rti, 4) => {
                let next = Self {
                    s: self.s.wrapping_add(1),
                    step: Step::Execute {
                        ir,
                        t: 5,
                        latch: u16::from(data),
                    },
                    ..self
                };
                (next, BusCycle::read(next.stack_addr()))
            }
            (StackOp::Rti, 5) => {
                let pc = u16::from_le_bytes([latch as u8, data]);
                Self { pc, ..self }.fetch_opcode()
            }
            _ => unreachable!("stack op has no cycle {t}"),
        }
    }

    fn advance(self, data: u8) -> (Self, BusCycle) {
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
                    step: Step::LoadVector { lo: data },
                    ..self
                },
                BusCycle::read(0xFFFD),
            ),
            Step::LoadVector { lo } => {
                let pc = u16::from_le_bytes([lo, data]);
                Self { pc, ..self }.fetch_opcode()
            }
            Step::Decode { interrupt: None } => self.decode(data),
            Step::Decode {
                interrupt: Some(source),
            } => {
                let ir = Instruction {
                    op: Operation::Stack(StackOp::Interrupt(source)),
                    mode: Mode::Stack,
                    mnemonic: match source {
                        Source::Nmi => "NMI",
                        _ => "IRQ",
                    },
                };
                let step = Step::Execute { ir, t: 1, latch: 0 };
                let nmi_pending = self.nmi_pending && source != Source::Nmi;
                (
                    Self {
                        step,
                        nmi_pending,
                        ..self
                    },
                    BusCycle::read(self.pc),
                )
            }
            Step::Execute { ir, t, latch } => self.execute(ir, t, latch, data),
            Step::ModifyWrite { op, addr, value } => {
                let (result, p) = alu::evaluate(op, self.a, value, self.p);
                (
                    Self {
                        p,
                        step: Step::Finish,
                        ..self
                    },
                    BusCycle::write(addr, result),
                )
            }
            Step::Jammed { .. } => (self, BusCycle::read(0xFFFF)),
            Step::Finish => self.fetch_opcode(),
        }
    }

    const fn vector(source: Source) -> u16 {
        match source {
            Source::Nmi => 0xFFFA,
            Source::Brk | Source::Irq => 0xFFFE,
        }
    }
}

impl Processor for Cpu {
    type Input = Input;
    type Output = BusCycle;

    fn tick(self, input: Input) -> (Self, BusCycle) {
        let (next, cycle) = self.advance(input.data);
        let irq_due = input.irq && !next.p.is_set(Flag::InterruptDisable);
        let nmi_pending = next.nmi_pending || (input.nmi && !next.nmi_line);
        (
            Self {
                irq_due,
                nmi_pending,
                nmi_line: input.nmi,
                ..next
            },
            cycle,
        )
    }
}
