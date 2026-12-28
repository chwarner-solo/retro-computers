#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StackOp {
    Push(Reg),
    Pull(Reg),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AluOp {
    Adc,
    And,
    Ora,
    Eor,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reg {
    A,
    X,
    Y,
    S,
    P,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Operation {
    Load(Reg),
    Store(Reg),
    Compare(Reg),
    Transfer(Reg, Reg),
    Jmp,
    Clc,
    Sec,
    Cli,
    Sei,
    Cld,
    Sed,
    Branch(Flag, bool),
    Dey,
    Iny,
    Dex,
    Inx,
    Nop,
    Alu(AluOp),
    Stack(StackOp),
}

impl Operation {
    pub(crate) const fn is_store(self) -> bool {
        matches!(self, Self::Store(_))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Immediate,
    Implied,
    ZeroPage,
    ZeroPageX,
    ZeroPageY,
    Absolute,
    AbsoluteX,
    AbsoluteY,
    IndirectX,
    IndirectY,
    Relative,
    Stack,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Instruction {
    pub op: Operation,
    pub mode: Mode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Flag {
    Carry,
    Zero,
    Overflow,
    Negative,
}

pub(crate) const OPCODES: [Option<Instruction>; 256] = {
    let mut table = [None; 256];

    table[0x01] = Some(Instruction {
        op: Operation::Alu(AluOp::Ora),
        mode: Mode::IndirectX,
    });
    table[0x05] = Some(Instruction {
        op: Operation::Alu(AluOp::Ora),
        mode: Mode::ZeroPage,
    });
    table[0x08] = Some(Instruction {
        op: Operation::Stack(StackOp::Push(Reg::P)),
        mode: Mode::Stack,
    });
    table[0x09] = Some(Instruction {
        op: Operation::Alu(AluOp::Ora),
        mode: Mode::Immediate,
    });
    table[0x0D] = Some(Instruction {
        op: Operation::Alu(AluOp::Ora),
        mode: Mode::Absolute,
    });
    table[0x10] = Some(Instruction {
        op: Operation::Branch(Flag::Negative, false),
        mode: Mode::Relative,
    });
    table[0x11] = Some(Instruction {
        op: Operation::Alu(AluOp::Ora),
        mode: Mode::IndirectY,
    });
    table[0x15] = Some(Instruction {
        op: Operation::Alu(AluOp::Ora),
        mode: Mode::ZeroPageX,
    });
    table[0x18] = Some(Instruction {
        op: Operation::Clc,
        mode: Mode::Implied,
    });
    table[0x19] = Some(Instruction {
        op: Operation::Alu(AluOp::Ora),
        mode: Mode::AbsoluteY,
    });
    table[0x1D] = Some(Instruction {
        op: Operation::Alu(AluOp::Ora),
        mode: Mode::AbsoluteX,
    });
    table[0x21] = Some(Instruction {
        op: Operation::Alu(AluOp::And),
        mode: Mode::IndirectX,
    });
    table[0x25] = Some(Instruction {
        op: Operation::Alu(AluOp::And),
        mode: Mode::ZeroPage,
    });
    table[0x28] = Some(Instruction {
        op: Operation::Stack(StackOp::Pull(Reg::P)),
        mode: Mode::Stack,
    });
    table[0x29] = Some(Instruction {
        op: Operation::Alu(AluOp::And),
        mode: Mode::Immediate,
    });
    table[0x2D] = Some(Instruction {
        op: Operation::Alu(AluOp::And),
        mode: Mode::Absolute,
    });
    table[0x30] = Some(Instruction {
        op: Operation::Branch(Flag::Negative, true),
        mode: Mode::Relative,
    });
    table[0x31] = Some(Instruction {
        op: Operation::Alu(AluOp::And),
        mode: Mode::IndirectY,
    });
    table[0x35] = Some(Instruction {
        op: Operation::Alu(AluOp::And),
        mode: Mode::ZeroPageX,
    });
    table[0x38] = Some(Instruction {
        op: Operation::Sec,
        mode: Mode::Implied,
    });
    table[0x39] = Some(Instruction {
        op: Operation::Alu(AluOp::And),
        mode: Mode::AbsoluteY,
    });
    table[0x3D] = Some(Instruction {
        op: Operation::Alu(AluOp::And),
        mode: Mode::AbsoluteX,
    });
    table[0x41] = Some(Instruction {
        op: Operation::Alu(AluOp::Eor),
        mode: Mode::IndirectX,
    });
    table[0x45] = Some(Instruction {
        op: Operation::Alu(AluOp::Eor),
        mode: Mode::ZeroPage,
    });
    table[0x48] = Some(Instruction {
        op: Operation::Stack(StackOp::Push(Reg::A)),
        mode: Mode::Stack,
    });
    table[0x49] = Some(Instruction {
        op: Operation::Alu(AluOp::Eor),
        mode: Mode::Immediate,
    });
    table[0x4C] = Some(Instruction {
        op: Operation::Jmp,
        mode: Mode::Absolute,
    });
    table[0x4D] = Some(Instruction {
        op: Operation::Alu(AluOp::Eor),
        mode: Mode::Absolute,
    });
    table[0x50] = Some(Instruction {
        op: Operation::Branch(Flag::Overflow, false),
        mode: Mode::Relative,
    });
    table[0x51] = Some(Instruction {
        op: Operation::Alu(AluOp::Eor),
        mode: Mode::IndirectY,
    });
    table[0x55] = Some(Instruction {
        op: Operation::Alu(AluOp::Eor),
        mode: Mode::ZeroPageX,
    });
    table[0x58] = Some(Instruction {
        op: Operation::Cli,
        mode: Mode::Implied,
    });
    table[0x59] = Some(Instruction {
        op: Operation::Alu(AluOp::Eor),
        mode: Mode::AbsoluteY,
    });
    table[0x5D] = Some(Instruction {
        op: Operation::Alu(AluOp::Eor),
        mode: Mode::AbsoluteX,
    });
    table[0x61] = Some(Instruction {
        op: Operation::Alu(AluOp::Adc),
        mode: Mode::IndirectX,
    });
    table[0x65] = Some(Instruction {
        op: Operation::Alu(AluOp::Adc),
        mode: Mode::ZeroPage,
    });
    table[0x68] = Some(Instruction {
        op: Operation::Stack(StackOp::Pull(Reg::A)),
        mode: Mode::Stack,
    });
    table[0x69] = Some(Instruction {
        op: Operation::Alu(AluOp::Adc),
        mode: Mode::Immediate,
    });
    table[0x6D] = Some(Instruction {
        op: Operation::Alu(AluOp::Adc),
        mode: Mode::Absolute,
    });
    table[0x70] = Some(Instruction {
        op: Operation::Branch(Flag::Overflow, true),
        mode: Mode::Relative,
    });
    table[0x71] = Some(Instruction {
        op: Operation::Alu(AluOp::Adc),
        mode: Mode::IndirectY,
    });
    table[0x75] = Some(Instruction {
        op: Operation::Alu(AluOp::Adc),
        mode: Mode::ZeroPageX,
    });
    table[0x78] = Some(Instruction {
        op: Operation::Sei,
        mode: Mode::Implied,
    });
    table[0x79] = Some(Instruction {
        op: Operation::Alu(AluOp::Adc),
        mode: Mode::AbsoluteY,
    });
    table[0x7D] = Some(Instruction {
        op: Operation::Alu(AluOp::Adc),
        mode: Mode::AbsoluteX,
    });
    table[0x81] = Some(Instruction {
        op: Operation::Store(Reg::A),
        mode: Mode::IndirectX,
    });
    table[0x84] = Some(Instruction {
        op: Operation::Store(Reg::Y),
        mode: Mode::ZeroPage,
    });
    table[0x85] = Some(Instruction {
        op: Operation::Store(Reg::A),
        mode: Mode::ZeroPage,
    });
    table[0x86] = Some(Instruction {
        op: Operation::Store(Reg::X),
        mode: Mode::ZeroPage,
    });
    table[0x88] = Some(Instruction {
        op: Operation::Dey,
        mode: Mode::Implied,
    });
    table[0x8A] = Some(Instruction {
        op: Operation::Transfer(Reg::X, Reg::A),
        mode: Mode::Implied,
    });
    table[0x8C] = Some(Instruction {
        op: Operation::Store(Reg::Y),
        mode: Mode::Absolute,
    });
    table[0x8D] = Some(Instruction {
        op: Operation::Store(Reg::A),
        mode: Mode::Absolute,
    });
    table[0x8E] = Some(Instruction {
        op: Operation::Store(Reg::X),
        mode: Mode::Absolute,
    });
    table[0x90] = Some(Instruction {
        op: Operation::Branch(Flag::Carry, false),
        mode: Mode::Relative,
    });
    table[0x91] = Some(Instruction {
        op: Operation::Store(Reg::A),
        mode: Mode::IndirectY,
    });
    table[0x94] = Some(Instruction {
        op: Operation::Store(Reg::Y),
        mode: Mode::ZeroPageX,
    });
    table[0x95] = Some(Instruction {
        op: Operation::Store(Reg::A),
        mode: Mode::ZeroPageX,
    });
    table[0x96] = Some(Instruction {
        op: Operation::Store(Reg::X),
        mode: Mode::ZeroPageY,
    });
    table[0x98] = Some(Instruction {
        op: Operation::Transfer(Reg::Y, Reg::A),
        mode: Mode::Implied,
    });
    table[0x99] = Some(Instruction {
        op: Operation::Store(Reg::A),
        mode: Mode::AbsoluteY,
    });
    table[0x9A] = Some(Instruction {
        op: Operation::Transfer(Reg::X, Reg::S),
        mode: Mode::Implied,
    });
    table[0x9D] = Some(Instruction {
        op: Operation::Store(Reg::A),
        mode: Mode::AbsoluteX,
    });
    table[0xA0] = Some(Instruction {
        op: Operation::Load(Reg::Y),
        mode: Mode::Immediate,
    });
    table[0xA1] = Some(Instruction {
        op: Operation::Load(Reg::A),
        mode: Mode::IndirectX,
    });
    table[0xA2] = Some(Instruction {
        op: Operation::Load(Reg::X),
        mode: Mode::Immediate,
    });
    table[0xA4] = Some(Instruction {
        op: Operation::Load(Reg::Y),
        mode: Mode::ZeroPage,
    });
    table[0xA5] = Some(Instruction {
        op: Operation::Load(Reg::A),
        mode: Mode::ZeroPage,
    });
    table[0xA6] = Some(Instruction {
        op: Operation::Load(Reg::X),
        mode: Mode::ZeroPage,
    });
    table[0xA8] = Some(Instruction {
        op: Operation::Transfer(Reg::A, Reg::Y),
        mode: Mode::Implied,
    });
    table[0xA9] = Some(Instruction {
        op: Operation::Load(Reg::A),
        mode: Mode::Immediate,
    });
    table[0xAA] = Some(Instruction {
        op: Operation::Transfer(Reg::A, Reg::X),
        mode: Mode::Implied,
    });
    table[0xAC] = Some(Instruction {
        op: Operation::Load(Reg::Y),
        mode: Mode::Absolute,
    });
    table[0xAD] = Some(Instruction {
        op: Operation::Load(Reg::A),
        mode: Mode::Absolute,
    });
    table[0xAE] = Some(Instruction {
        op: Operation::Load(Reg::X),
        mode: Mode::Absolute,
    });
    table[0xB0] = Some(Instruction {
        op: Operation::Branch(Flag::Carry, true),
        mode: Mode::Relative,
    });
    table[0xB1] = Some(Instruction {
        op: Operation::Load(Reg::A),
        mode: Mode::IndirectY,
    });
    table[0xB4] = Some(Instruction {
        op: Operation::Load(Reg::Y),
        mode: Mode::ZeroPageX,
    });
    table[0xB5] = Some(Instruction {
        op: Operation::Load(Reg::A),
        mode: Mode::ZeroPageX,
    });
    table[0xB6] = Some(Instruction {
        op: Operation::Load(Reg::X),
        mode: Mode::ZeroPageY,
    });
    table[0xB9] = Some(Instruction {
        op: Operation::Load(Reg::A),
        mode: Mode::AbsoluteY,
    });
    table[0xBA] = Some(Instruction {
        op: Operation::Transfer(Reg::S, Reg::X),
        mode: Mode::Implied,
    });
    table[0xBC] = Some(Instruction {
        op: Operation::Load(Reg::Y),
        mode: Mode::AbsoluteX,
    });
    table[0xBD] = Some(Instruction {
        op: Operation::Load(Reg::A),
        mode: Mode::AbsoluteX,
    });
    table[0xBE] = Some(Instruction {
        op: Operation::Load(Reg::X),
        mode: Mode::AbsoluteY,
    });
    table[0xC0] = Some(Instruction {
        op: Operation::Compare(Reg::Y),
        mode: Mode::Immediate,
    });
    table[0xC1] = Some(Instruction {
        op: Operation::Compare(Reg::A),
        mode: Mode::IndirectX,
    });
    table[0xC4] = Some(Instruction {
        op: Operation::Compare(Reg::Y),
        mode: Mode::ZeroPage,
    });
    table[0xC5] = Some(Instruction {
        op: Operation::Compare(Reg::A),
        mode: Mode::ZeroPage,
    });
    table[0xC8] = Some(Instruction {
        op: Operation::Iny,
        mode: Mode::Implied,
    });
    table[0xC9] = Some(Instruction {
        op: Operation::Compare(Reg::A),
        mode: Mode::Immediate,
    });
    table[0xCA] = Some(Instruction {
        op: Operation::Dex,
        mode: Mode::Implied,
    });
    table[0xCC] = Some(Instruction {
        op: Operation::Compare(Reg::Y),
        mode: Mode::Absolute,
    });
    table[0xCD] = Some(Instruction {
        op: Operation::Compare(Reg::A),
        mode: Mode::Absolute,
    });
    table[0xD0] = Some(Instruction {
        op: Operation::Branch(Flag::Zero, false),
        mode: Mode::Relative,
    });
    table[0xD1] = Some(Instruction {
        op: Operation::Compare(Reg::A),
        mode: Mode::IndirectY,
    });
    table[0xD5] = Some(Instruction {
        op: Operation::Compare(Reg::A),
        mode: Mode::ZeroPageX,
    });
    table[0xD8] = Some(Instruction {
        op: Operation::Cld,
        mode: Mode::Implied,
    });
    table[0xD9] = Some(Instruction {
        op: Operation::Compare(Reg::A),
        mode: Mode::AbsoluteY,
    });
    table[0xDD] = Some(Instruction {
        op: Operation::Compare(Reg::A),
        mode: Mode::AbsoluteX,
    });
    table[0xE0] = Some(Instruction {
        op: Operation::Compare(Reg::X),
        mode: Mode::Immediate,
    });
    table[0xE4] = Some(Instruction {
        op: Operation::Compare(Reg::X),
        mode: Mode::ZeroPage,
    });
    table[0xE8] = Some(Instruction {
        op: Operation::Inx,
        mode: Mode::Implied,
    });
    table[0xEA] = Some(Instruction {
        op: Operation::Nop,
        mode: Mode::Implied,
    });
    table[0xEC] = Some(Instruction {
        op: Operation::Compare(Reg::X),
        mode: Mode::Absolute,
    });
    table[0xF0] = Some(Instruction {
        op: Operation::Branch(Flag::Zero, true),
        mode: Mode::Relative,
    });
    table[0xF8] = Some(Instruction {
        op: Operation::Sed,
        mode: Mode::Implied,
    });
    table
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alu_group_follows_the_opcode_pattern() {
        let ops = [
            (0x00, AluOp::Ora),
            (0x20, AluOp::And),
            (0x40, AluOp::Eor),
            (0x60, AluOp::Adc),
        ];
        let modes = [
            (0x01, Mode::IndirectX),
            (0x05, Mode::ZeroPage),
            (0x09, Mode::Immediate),
            (0x0D, Mode::Absolute),
            (0x11, Mode::IndirectY),
            (0x15, Mode::ZeroPageX),
            (0x19, Mode::AbsoluteY),
            (0x1D, Mode::AbsoluteX),
        ];

        for (base, op) in ops {
            for (offset, mode) in modes {
                let opcode: usize = base + offset;
                let expected = Instruction {
                    op: Operation::Alu(op),
                    mode,
                };
                assert_eq!(OPCODES[opcode], Some(expected), "opcode {opcode:#04x}");
            }
        }
    }
}

#[test]
fn accumulator_group_follows_the_opcode_pattern() {
    let ops = [
        (0x00, Operation::Alu(AluOp::Ora)),
        (0x20, Operation::Alu(AluOp::And)),
        (0x40, Operation::Alu(AluOp::Eor)),
        (0x60, Operation::Alu(AluOp::Adc)),
        (0xA0, Operation::Load(Reg::A)),
        (0xC0, Operation::Compare(Reg::A)),
    ];
    // modes array unchanged
    let modes = [
        (0x01, Mode::IndirectX),
        (0x05, Mode::ZeroPage),
        (0x09, Mode::Immediate),
        (0x0D, Mode::Absolute),
        (0x11, Mode::IndirectY),
        (0x15, Mode::ZeroPageX),
        (0x19, Mode::AbsoluteY),
        (0x1D, Mode::AbsoluteX),
    ];

    for (base, op) in ops {
        for (offset, mode) in modes {
            let opcode: usize = base + offset;
            let expected = Instruction { op, mode };
            assert_eq!(OPCODES[opcode], Some(expected), "opcode {opcode:#04x}");
        }
    }
}
