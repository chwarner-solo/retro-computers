#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StackOp {
    Push(Reg),
    Pull(Reg),
    Call,
    Return,
    Rti,
    Interrupt(Source),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Source {
    Brk,
    Irq,
    Nmi,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AluOp {
    Adc,
    And,
    Ora,
    Eor,
    Bit,
    Asl,
    Lsr,
    Rol,
    Ror,
    Inc,
    Dec,
    Sbc,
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
    Branch(Flag, bool),
    Nop,
    Alu(AluOp),
    Accumulator(AluOp),
    Modify(AluOp),
    Stack(StackOp),
    SetFlag(Flag, bool),
    Increment(Reg),
    Decrement(Reg),
}

impl Operation {
    pub(crate) const fn is_store(self) -> bool {
        matches!(self, Self::Store(_) | Self::Modify(_))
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
    Indirect,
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
    InterruptDisable,
    Decimal,
    Overflow,
    Negative,
}

pub(crate) const OPCODES: [Option<Instruction>; 256] = {
    let mut table = [None; 256];

    table[0x00] = ins(
        Operation::Stack(StackOp::Interrupt(Source::Brk)),
        Mode::Stack,
    );
    table[0x01] = ins(Operation::Alu(AluOp::Ora), Mode::IndirectX);
    table[0x05] = ins(Operation::Alu(AluOp::Ora), Mode::ZeroPage);
    table[0x06] = ins(Operation::Modify(AluOp::Asl), Mode::ZeroPage);
    table[0x08] = ins(Operation::Stack(StackOp::Push(Reg::P)), Mode::Stack);
    table[0x09] = ins(Operation::Alu(AluOp::Ora), Mode::Immediate);
    table[0x0A] = ins(Operation::Accumulator(AluOp::Asl), Mode::Implied);
    table[0x0D] = ins(Operation::Alu(AluOp::Ora), Mode::Absolute);
    table[0x0E] = ins(Operation::Modify(AluOp::Asl), Mode::Absolute);
    table[0x10] = ins(Operation::Branch(Flag::Negative, false), Mode::Relative);
    table[0x11] = ins(Operation::Alu(AluOp::Ora), Mode::IndirectY);
    table[0x15] = ins(Operation::Alu(AluOp::Ora), Mode::ZeroPageX);
    table[0x16] = ins(Operation::Modify(AluOp::Asl), Mode::ZeroPageX);
    table[0x18] = ins(Operation::SetFlag(Flag::Carry, false), Mode::Implied);
    table[0x19] = ins(Operation::Alu(AluOp::Ora), Mode::AbsoluteY);
    table[0x1D] = ins(Operation::Alu(AluOp::Ora), Mode::AbsoluteX);
    table[0x1E] = ins(Operation::Modify(AluOp::Asl), Mode::AbsoluteX);
    table[0x20] = ins(Operation::Stack(StackOp::Call), Mode::Stack);
    table[0x21] = ins(Operation::Alu(AluOp::And), Mode::IndirectX);
    table[0x24] = ins(Operation::Alu(AluOp::Bit), Mode::ZeroPage);
    table[0x25] = ins(Operation::Alu(AluOp::And), Mode::ZeroPage);
    table[0x26] = ins(Operation::Modify(AluOp::Rol), Mode::ZeroPage);
    table[0x28] = ins(Operation::Stack(StackOp::Pull(Reg::P)), Mode::Stack);
    table[0x29] = ins(Operation::Alu(AluOp::And), Mode::Immediate);
    table[0x2A] = ins(Operation::Accumulator(AluOp::Rol), Mode::Implied);
    table[0x2C] = ins(Operation::Alu(AluOp::Bit), Mode::Absolute);
    table[0x2D] = ins(Operation::Alu(AluOp::And), Mode::Absolute);
    table[0x2E] = ins(Operation::Modify(AluOp::Rol), Mode::Absolute);
    table[0x30] = ins(Operation::Branch(Flag::Negative, true), Mode::Relative);
    table[0x31] = ins(Operation::Alu(AluOp::And), Mode::IndirectY);
    table[0x35] = ins(Operation::Alu(AluOp::And), Mode::ZeroPageX);
    table[0x36] = ins(Operation::Modify(AluOp::Rol), Mode::ZeroPageX);
    table[0x38] = ins(Operation::SetFlag(Flag::Carry, true), Mode::Implied);
    table[0x39] = ins(Operation::Alu(AluOp::And), Mode::AbsoluteY);
    table[0x3D] = ins(Operation::Alu(AluOp::And), Mode::AbsoluteX);
    table[0x3E] = ins(Operation::Modify(AluOp::Rol), Mode::AbsoluteX);
    table[0x40] = ins(Operation::Stack(StackOp::Rti), Mode::Stack);
    table[0x41] = ins(Operation::Alu(AluOp::Eor), Mode::IndirectX);
    table[0x45] = ins(Operation::Alu(AluOp::Eor), Mode::ZeroPage);
    table[0x46] = ins(Operation::Modify(AluOp::Lsr), Mode::ZeroPage);
    table[0x48] = ins(Operation::Stack(StackOp::Push(Reg::A)), Mode::Stack);
    table[0x49] = ins(Operation::Alu(AluOp::Eor), Mode::Immediate);
    table[0x4A] = ins(Operation::Accumulator(AluOp::Lsr), Mode::Implied);
    table[0x4C] = ins(Operation::Jmp, Mode::Absolute);
    table[0x4D] = ins(Operation::Alu(AluOp::Eor), Mode::Absolute);
    table[0x4E] = ins(Operation::Modify(AluOp::Lsr), Mode::Absolute);
    table[0x50] = ins(Operation::Branch(Flag::Overflow, false), Mode::Relative);
    table[0x51] = ins(Operation::Alu(AluOp::Eor), Mode::IndirectY);
    table[0x55] = ins(Operation::Alu(AluOp::Eor), Mode::ZeroPageX);
    table[0x56] = ins(Operation::Modify(AluOp::Lsr), Mode::ZeroPageX);
    table[0x58] = ins(
        Operation::SetFlag(Flag::InterruptDisable, false),
        Mode::Implied,
    );
    table[0x59] = ins(Operation::Alu(AluOp::Eor), Mode::AbsoluteY);
    table[0x5D] = ins(Operation::Alu(AluOp::Eor), Mode::AbsoluteX);
    table[0x5E] = ins(Operation::Modify(AluOp::Lsr), Mode::AbsoluteX);
    table[0x60] = ins(Operation::Stack(StackOp::Return), Mode::Stack);
    table[0x61] = ins(Operation::Alu(AluOp::Adc), Mode::IndirectX);
    table[0x65] = ins(Operation::Alu(AluOp::Adc), Mode::ZeroPage);
    table[0x66] = ins(Operation::Modify(AluOp::Ror), Mode::ZeroPage);
    table[0x68] = ins(Operation::Stack(StackOp::Pull(Reg::A)), Mode::Stack);
    table[0x69] = ins(Operation::Alu(AluOp::Adc), Mode::Immediate);
    table[0x6A] = ins(Operation::Accumulator(AluOp::Ror), Mode::Implied);
    table[0x6C] = ins(Operation::Jmp, Mode::Indirect);
    table[0x6D] = ins(Operation::Alu(AluOp::Adc), Mode::Absolute);
    table[0x6E] = ins(Operation::Modify(AluOp::Ror), Mode::Absolute);
    table[0x70] = ins(Operation::Branch(Flag::Overflow, true), Mode::Relative);
    table[0x71] = ins(Operation::Alu(AluOp::Adc), Mode::IndirectY);
    table[0x75] = ins(Operation::Alu(AluOp::Adc), Mode::ZeroPageX);
    table[0x76] = ins(Operation::Modify(AluOp::Ror), Mode::ZeroPageX);
    table[0x78] = ins(
        Operation::SetFlag(Flag::InterruptDisable, true),
        Mode::Implied,
    );
    table[0x79] = ins(Operation::Alu(AluOp::Adc), Mode::AbsoluteY);
    table[0x7D] = ins(Operation::Alu(AluOp::Adc), Mode::AbsoluteX);
    table[0x7E] = ins(Operation::Modify(AluOp::Ror), Mode::AbsoluteX);
    table[0x81] = ins(Operation::Store(Reg::A), Mode::IndirectX);
    table[0x84] = ins(Operation::Store(Reg::Y), Mode::ZeroPage);
    table[0x85] = ins(Operation::Store(Reg::A), Mode::ZeroPage);
    table[0x86] = ins(Operation::Store(Reg::X), Mode::ZeroPage);
    table[0x88] = ins(Operation::Decrement(Reg::Y), Mode::Implied);
    table[0x8A] = ins(Operation::Transfer(Reg::X, Reg::A), Mode::Implied);
    table[0x8C] = ins(Operation::Store(Reg::Y), Mode::Absolute);
    table[0x8D] = ins(Operation::Store(Reg::A), Mode::Absolute);
    table[0x8E] = ins(Operation::Store(Reg::X), Mode::Absolute);
    table[0x90] = ins(Operation::Branch(Flag::Carry, false), Mode::Relative);
    table[0x91] = ins(Operation::Store(Reg::A), Mode::IndirectY);
    table[0x94] = ins(Operation::Store(Reg::Y), Mode::ZeroPageX);
    table[0x95] = ins(Operation::Store(Reg::A), Mode::ZeroPageX);
    table[0x96] = ins(Operation::Store(Reg::X), Mode::ZeroPageY);
    table[0x98] = ins(Operation::Transfer(Reg::Y, Reg::A), Mode::Implied);
    table[0x99] = ins(Operation::Store(Reg::A), Mode::AbsoluteY);
    table[0x9A] = ins(Operation::Transfer(Reg::X, Reg::S), Mode::Implied);
    table[0x9D] = ins(Operation::Store(Reg::A), Mode::AbsoluteX);
    table[0xA0] = ins(Operation::Load(Reg::Y), Mode::Immediate);
    table[0xA1] = ins(Operation::Load(Reg::A), Mode::IndirectX);
    table[0xA2] = ins(Operation::Load(Reg::X), Mode::Immediate);
    table[0xA4] = ins(Operation::Load(Reg::Y), Mode::ZeroPage);
    table[0xA5] = ins(Operation::Load(Reg::A), Mode::ZeroPage);
    table[0xA6] = ins(Operation::Load(Reg::X), Mode::ZeroPage);
    table[0xA8] = ins(Operation::Transfer(Reg::A, Reg::Y), Mode::Implied);
    table[0xA9] = ins(Operation::Load(Reg::A), Mode::Immediate);
    table[0xAA] = ins(Operation::Transfer(Reg::A, Reg::X), Mode::Implied);
    table[0xAC] = ins(Operation::Load(Reg::Y), Mode::Absolute);
    table[0xAD] = ins(Operation::Load(Reg::A), Mode::Absolute);
    table[0xAE] = ins(Operation::Load(Reg::X), Mode::Absolute);
    table[0xB0] = ins(Operation::Branch(Flag::Carry, true), Mode::Relative);
    table[0xB1] = ins(Operation::Load(Reg::A), Mode::IndirectY);
    table[0xB4] = ins(Operation::Load(Reg::Y), Mode::ZeroPageX);
    table[0xB5] = ins(Operation::Load(Reg::A), Mode::ZeroPageX);
    table[0xB6] = ins(Operation::Load(Reg::X), Mode::ZeroPageY);
    table[0xB8] = ins(Operation::SetFlag(Flag::Overflow, false), Mode::Implied);
    table[0xB9] = ins(Operation::Load(Reg::A), Mode::AbsoluteY);
    table[0xBA] = ins(Operation::Transfer(Reg::S, Reg::X), Mode::Implied);
    table[0xBC] = ins(Operation::Load(Reg::Y), Mode::AbsoluteX);
    table[0xBD] = ins(Operation::Load(Reg::A), Mode::AbsoluteX);
    table[0xBE] = ins(Operation::Load(Reg::X), Mode::AbsoluteY);
    table[0xC0] = ins(Operation::Compare(Reg::Y), Mode::Immediate);
    table[0xC1] = ins(Operation::Compare(Reg::A), Mode::IndirectX);
    table[0xC4] = ins(Operation::Compare(Reg::Y), Mode::ZeroPage);
    table[0xC5] = ins(Operation::Compare(Reg::A), Mode::ZeroPage);
    table[0xC6] = ins(Operation::Modify(AluOp::Dec), Mode::ZeroPage);
    table[0xC8] = ins(Operation::Increment(Reg::Y), Mode::Implied);
    table[0xC9] = ins(Operation::Compare(Reg::A), Mode::Immediate);
    table[0xCA] = ins(Operation::Decrement(Reg::X), Mode::Implied);
    table[0xCC] = ins(Operation::Compare(Reg::Y), Mode::Absolute);
    table[0xCD] = ins(Operation::Compare(Reg::A), Mode::Absolute);
    table[0xCE] = ins(Operation::Modify(AluOp::Dec), Mode::Absolute);
    table[0xD0] = ins(Operation::Branch(Flag::Zero, false), Mode::Relative);
    table[0xD1] = ins(Operation::Compare(Reg::A), Mode::IndirectY);
    table[0xD5] = ins(Operation::Compare(Reg::A), Mode::ZeroPageX);
    table[0xD6] = ins(Operation::Modify(AluOp::Dec), Mode::ZeroPageX);
    table[0xD8] = ins(Operation::SetFlag(Flag::Decimal, false), Mode::Implied);
    table[0xD9] = ins(Operation::Compare(Reg::A), Mode::AbsoluteY);
    table[0xDD] = ins(Operation::Compare(Reg::A), Mode::AbsoluteX);
    table[0xDE] = ins(Operation::Modify(AluOp::Dec), Mode::AbsoluteX);
    table[0xE0] = ins(Operation::Compare(Reg::X), Mode::Immediate);
    table[0xE1] = ins(Operation::Alu(AluOp::Sbc), Mode::IndirectX);
    table[0xE4] = ins(Operation::Compare(Reg::X), Mode::ZeroPage);
    table[0xE5] = ins(Operation::Alu(AluOp::Sbc), Mode::ZeroPage);
    table[0xE6] = ins(Operation::Modify(AluOp::Inc), Mode::ZeroPage);
    table[0xE8] = ins(Operation::Increment(Reg::X), Mode::Implied);
    table[0xE9] = ins(Operation::Alu(AluOp::Sbc), Mode::Immediate);
    table[0xEA] = ins(Operation::Nop, Mode::Implied);
    table[0xEC] = ins(Operation::Compare(Reg::X), Mode::Absolute);
    table[0xED] = ins(Operation::Alu(AluOp::Sbc), Mode::Absolute);
    table[0xEE] = ins(Operation::Modify(AluOp::Inc), Mode::Absolute);
    table[0xF0] = ins(Operation::Branch(Flag::Zero, true), Mode::Relative);
    table[0xF1] = ins(Operation::Alu(AluOp::Sbc), Mode::IndirectY);
    table[0xF5] = ins(Operation::Alu(AluOp::Sbc), Mode::ZeroPageX);
    table[0xF6] = ins(Operation::Modify(AluOp::Inc), Mode::ZeroPageX);
    table[0xF8] = ins(Operation::SetFlag(Flag::Decimal, true), Mode::Implied);
    table[0xF9] = ins(Operation::Alu(AluOp::Sbc), Mode::AbsoluteY);
    table[0xFD] = ins(Operation::Alu(AluOp::Sbc), Mode::AbsoluteX);
    table[0xFE] = ins(Operation::Modify(AluOp::Inc), Mode::AbsoluteX);
    table
};

const fn ins(op: Operation, mode: Mode) -> Option<Instruction> {
    Some(Instruction { op, mode })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accumulator_group_follows_the_opcode_pattern() {
        let ops = [
            (0x00, Operation::Alu(AluOp::Ora)),
            (0x20, Operation::Alu(AluOp::And)),
            (0x40, Operation::Alu(AluOp::Eor)),
            (0x60, Operation::Alu(AluOp::Adc)),
            (0xA0, Operation::Load(Reg::A)),
            (0xC0, Operation::Compare(Reg::A)),
            (0xE0, Operation::Alu(AluOp::Sbc)),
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

    #[test]
    fn modify_group_follows_the_opcode_pattern() {
        let ops = [
            (0x00, AluOp::Asl),
            (0x20, AluOp::Rol),
            (0x40, AluOp::Lsr),
            (0x60, AluOp::Ror),
            (0xC0, AluOp::Dec),
            (0xE0, AluOp::Inc),
        ];
        let modes = [
            (0x06, Mode::ZeroPage),
            (0x16, Mode::ZeroPageX),
            (0x0E, Mode::Absolute),
            (0x1E, Mode::AbsoluteX),
        ];

        for (base, op) in ops {
            for (offset, mode) in modes {
                let opcode: usize = base + offset;
                let expected = Instruction {
                    op: Operation::Modify(op),
                    mode,
                };
                assert_eq!(OPCODES[opcode], Some(expected), "opcode {opcode:#04x}");
            }
        }
    }
}
