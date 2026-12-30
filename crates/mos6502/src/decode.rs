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
    pub mnemonic: &'static str,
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
        "BRK",
        Operation::Stack(StackOp::Interrupt(Source::Brk)),
        Mode::Stack,
    );
    table[0x01] = ins("ORA", Operation::Alu(AluOp::Ora), Mode::IndirectX);
    table[0x05] = ins("ORA", Operation::Alu(AluOp::Ora), Mode::ZeroPage);
    table[0x06] = ins("ASL", Operation::Modify(AluOp::Asl), Mode::ZeroPage);
    table[0x08] = ins("PHP", Operation::Stack(StackOp::Push(Reg::P)), Mode::Stack);
    table[0x09] = ins("ORA", Operation::Alu(AluOp::Ora), Mode::Immediate);
    table[0x0A] = ins("ASL", Operation::Accumulator(AluOp::Asl), Mode::Implied);
    table[0x0D] = ins("ORA", Operation::Alu(AluOp::Ora), Mode::Absolute);
    table[0x0E] = ins("ASL", Operation::Modify(AluOp::Asl), Mode::Absolute);
    table[0x10] = ins(
        "BPL",
        Operation::Branch(Flag::Negative, false),
        Mode::Relative,
    );
    table[0x11] = ins("ORA", Operation::Alu(AluOp::Ora), Mode::IndirectY);
    table[0x15] = ins("ORA", Operation::Alu(AluOp::Ora), Mode::ZeroPageX);
    table[0x16] = ins("ASL", Operation::Modify(AluOp::Asl), Mode::ZeroPageX);
    table[0x18] = ins("CLC", Operation::SetFlag(Flag::Carry, false), Mode::Implied);
    table[0x19] = ins("ORA", Operation::Alu(AluOp::Ora), Mode::AbsoluteY);
    table[0x1D] = ins("ORA", Operation::Alu(AluOp::Ora), Mode::AbsoluteX);
    table[0x1E] = ins("ASL", Operation::Modify(AluOp::Asl), Mode::AbsoluteX);
    table[0x20] = ins("JSR", Operation::Stack(StackOp::Call), Mode::Stack);
    table[0x21] = ins("AND", Operation::Alu(AluOp::And), Mode::IndirectX);
    table[0x24] = ins("BIT", Operation::Alu(AluOp::Bit), Mode::ZeroPage);
    table[0x25] = ins("AND", Operation::Alu(AluOp::And), Mode::ZeroPage);
    table[0x26] = ins("ROL", Operation::Modify(AluOp::Rol), Mode::ZeroPage);
    table[0x28] = ins("PLP", Operation::Stack(StackOp::Pull(Reg::P)), Mode::Stack);
    table[0x29] = ins("AND", Operation::Alu(AluOp::And), Mode::Immediate);
    table[0x2A] = ins("ROL", Operation::Accumulator(AluOp::Rol), Mode::Implied);
    table[0x2C] = ins("BIT", Operation::Alu(AluOp::Bit), Mode::Absolute);
    table[0x2D] = ins("AND", Operation::Alu(AluOp::And), Mode::Absolute);
    table[0x2E] = ins("ROL", Operation::Modify(AluOp::Rol), Mode::Absolute);
    table[0x30] = ins(
        "BMI",
        Operation::Branch(Flag::Negative, true),
        Mode::Relative,
    );
    table[0x31] = ins("AND", Operation::Alu(AluOp::And), Mode::IndirectY);
    table[0x35] = ins("AND", Operation::Alu(AluOp::And), Mode::ZeroPageX);
    table[0x36] = ins("ROL", Operation::Modify(AluOp::Rol), Mode::ZeroPageX);
    table[0x38] = ins("SEC", Operation::SetFlag(Flag::Carry, true), Mode::Implied);
    table[0x39] = ins("AND", Operation::Alu(AluOp::And), Mode::AbsoluteY);
    table[0x3D] = ins("AND", Operation::Alu(AluOp::And), Mode::AbsoluteX);
    table[0x3E] = ins("ROL", Operation::Modify(AluOp::Rol), Mode::AbsoluteX);
    table[0x40] = ins("RTI", Operation::Stack(StackOp::Rti), Mode::Stack);
    table[0x41] = ins("EOR", Operation::Alu(AluOp::Eor), Mode::IndirectX);
    table[0x45] = ins("EOR", Operation::Alu(AluOp::Eor), Mode::ZeroPage);
    table[0x46] = ins("LSR", Operation::Modify(AluOp::Lsr), Mode::ZeroPage);
    table[0x48] = ins("PHA", Operation::Stack(StackOp::Push(Reg::A)), Mode::Stack);
    table[0x49] = ins("EOR", Operation::Alu(AluOp::Eor), Mode::Immediate);
    table[0x4A] = ins("LSR", Operation::Accumulator(AluOp::Lsr), Mode::Implied);
    table[0x4C] = ins("JMP", Operation::Jmp, Mode::Absolute);
    table[0x4D] = ins("EOR", Operation::Alu(AluOp::Eor), Mode::Absolute);
    table[0x4E] = ins("LSR", Operation::Modify(AluOp::Lsr), Mode::Absolute);
    table[0x50] = ins(
        "BVC",
        Operation::Branch(Flag::Overflow, false),
        Mode::Relative,
    );
    table[0x51] = ins("EOR", Operation::Alu(AluOp::Eor), Mode::IndirectY);
    table[0x55] = ins("EOR", Operation::Alu(AluOp::Eor), Mode::ZeroPageX);
    table[0x56] = ins("LSR", Operation::Modify(AluOp::Lsr), Mode::ZeroPageX);
    table[0x58] = ins(
        "CLI",
        Operation::SetFlag(Flag::InterruptDisable, false),
        Mode::Implied,
    );
    table[0x59] = ins("EOR", Operation::Alu(AluOp::Eor), Mode::AbsoluteY);
    table[0x5D] = ins("EOR", Operation::Alu(AluOp::Eor), Mode::AbsoluteX);
    table[0x5E] = ins("LSR", Operation::Modify(AluOp::Lsr), Mode::AbsoluteX);
    table[0x60] = ins("RTS", Operation::Stack(StackOp::Return), Mode::Stack);
    table[0x61] = ins("ADC", Operation::Alu(AluOp::Adc), Mode::IndirectX);
    table[0x65] = ins("ADC", Operation::Alu(AluOp::Adc), Mode::ZeroPage);
    table[0x66] = ins("ROR", Operation::Modify(AluOp::Ror), Mode::ZeroPage);
    table[0x68] = ins("PLA", Operation::Stack(StackOp::Pull(Reg::A)), Mode::Stack);
    table[0x69] = ins("ADC", Operation::Alu(AluOp::Adc), Mode::Immediate);
    table[0x6A] = ins("ROR", Operation::Accumulator(AluOp::Ror), Mode::Implied);
    table[0x6C] = ins("JMP", Operation::Jmp, Mode::Indirect);
    table[0x6D] = ins("ADC", Operation::Alu(AluOp::Adc), Mode::Absolute);
    table[0x6E] = ins("ROR", Operation::Modify(AluOp::Ror), Mode::Absolute);
    table[0x70] = ins(
        "BVS",
        Operation::Branch(Flag::Overflow, true),
        Mode::Relative,
    );
    table[0x71] = ins("ADC", Operation::Alu(AluOp::Adc), Mode::IndirectY);
    table[0x75] = ins("ADC", Operation::Alu(AluOp::Adc), Mode::ZeroPageX);
    table[0x76] = ins("ROR", Operation::Modify(AluOp::Ror), Mode::ZeroPageX);
    table[0x78] = ins(
        "SEI",
        Operation::SetFlag(Flag::InterruptDisable, true),
        Mode::Implied,
    );
    table[0x79] = ins("ADC", Operation::Alu(AluOp::Adc), Mode::AbsoluteY);
    table[0x7D] = ins("ADC", Operation::Alu(AluOp::Adc), Mode::AbsoluteX);
    table[0x7E] = ins("ROR", Operation::Modify(AluOp::Ror), Mode::AbsoluteX);
    table[0x81] = ins("STA", Operation::Store(Reg::A), Mode::IndirectX);
    table[0x84] = ins("STY", Operation::Store(Reg::Y), Mode::ZeroPage);
    table[0x85] = ins("STA", Operation::Store(Reg::A), Mode::ZeroPage);
    table[0x86] = ins("STX", Operation::Store(Reg::X), Mode::ZeroPage);
    table[0x88] = ins("DEY", Operation::Decrement(Reg::Y), Mode::Implied);
    table[0x8A] = ins("TXA", Operation::Transfer(Reg::X, Reg::A), Mode::Implied);
    table[0x8C] = ins("STY", Operation::Store(Reg::Y), Mode::Absolute);
    table[0x8D] = ins("STA", Operation::Store(Reg::A), Mode::Absolute);
    table[0x8E] = ins("STX", Operation::Store(Reg::X), Mode::Absolute);
    table[0x90] = ins("BCC", Operation::Branch(Flag::Carry, false), Mode::Relative);
    table[0x91] = ins("STA", Operation::Store(Reg::A), Mode::IndirectY);
    table[0x94] = ins("STY", Operation::Store(Reg::Y), Mode::ZeroPageX);
    table[0x95] = ins("STA", Operation::Store(Reg::A), Mode::ZeroPageX);
    table[0x96] = ins("STX", Operation::Store(Reg::X), Mode::ZeroPageY);
    table[0x98] = ins("TYA", Operation::Transfer(Reg::Y, Reg::A), Mode::Implied);
    table[0x99] = ins("STA", Operation::Store(Reg::A), Mode::AbsoluteY);
    table[0x9A] = ins("TXS", Operation::Transfer(Reg::X, Reg::S), Mode::Implied);
    table[0x9D] = ins("STA", Operation::Store(Reg::A), Mode::AbsoluteX);
    table[0xA0] = ins("LDY", Operation::Load(Reg::Y), Mode::Immediate);
    table[0xA1] = ins("LDA", Operation::Load(Reg::A), Mode::IndirectX);
    table[0xA2] = ins("LDX", Operation::Load(Reg::X), Mode::Immediate);
    table[0xA4] = ins("LDY", Operation::Load(Reg::Y), Mode::ZeroPage);
    table[0xA5] = ins("LDA", Operation::Load(Reg::A), Mode::ZeroPage);
    table[0xA6] = ins("LDX", Operation::Load(Reg::X), Mode::ZeroPage);
    table[0xA8] = ins("TAY", Operation::Transfer(Reg::A, Reg::Y), Mode::Implied);
    table[0xA9] = ins("LDA", Operation::Load(Reg::A), Mode::Immediate);
    table[0xAA] = ins("TAX", Operation::Transfer(Reg::A, Reg::X), Mode::Implied);
    table[0xAC] = ins("LDY", Operation::Load(Reg::Y), Mode::Absolute);
    table[0xAD] = ins("LDA", Operation::Load(Reg::A), Mode::Absolute);
    table[0xAE] = ins("LDX", Operation::Load(Reg::X), Mode::Absolute);
    table[0xB0] = ins("BCS", Operation::Branch(Flag::Carry, true), Mode::Relative);
    table[0xB1] = ins("LDA", Operation::Load(Reg::A), Mode::IndirectY);
    table[0xB4] = ins("LDY", Operation::Load(Reg::Y), Mode::ZeroPageX);
    table[0xB5] = ins("LDA", Operation::Load(Reg::A), Mode::ZeroPageX);
    table[0xB6] = ins("LDX", Operation::Load(Reg::X), Mode::ZeroPageY);
    table[0xB8] = ins(
        "CLV",
        Operation::SetFlag(Flag::Overflow, false),
        Mode::Implied,
    );
    table[0xB9] = ins("LDA", Operation::Load(Reg::A), Mode::AbsoluteY);
    table[0xBA] = ins("TSX", Operation::Transfer(Reg::S, Reg::X), Mode::Implied);
    table[0xBC] = ins("LDY", Operation::Load(Reg::Y), Mode::AbsoluteX);
    table[0xBD] = ins("LDA", Operation::Load(Reg::A), Mode::AbsoluteX);
    table[0xBE] = ins("LDX", Operation::Load(Reg::X), Mode::AbsoluteY);
    table[0xC0] = ins("CPY", Operation::Compare(Reg::Y), Mode::Immediate);
    table[0xC1] = ins("CMP", Operation::Compare(Reg::A), Mode::IndirectX);
    table[0xC4] = ins("CPY", Operation::Compare(Reg::Y), Mode::ZeroPage);
    table[0xC5] = ins("CMP", Operation::Compare(Reg::A), Mode::ZeroPage);
    table[0xC6] = ins("DEC", Operation::Modify(AluOp::Dec), Mode::ZeroPage);
    table[0xC8] = ins("INY", Operation::Increment(Reg::Y), Mode::Implied);
    table[0xC9] = ins("CMP", Operation::Compare(Reg::A), Mode::Immediate);
    table[0xCA] = ins("DEX", Operation::Decrement(Reg::X), Mode::Implied);
    table[0xCC] = ins("CPY", Operation::Compare(Reg::Y), Mode::Absolute);
    table[0xCD] = ins("CMP", Operation::Compare(Reg::A), Mode::Absolute);
    table[0xCE] = ins("DEC", Operation::Modify(AluOp::Dec), Mode::Absolute);
    table[0xD0] = ins("BNE", Operation::Branch(Flag::Zero, false), Mode::Relative);
    table[0xD1] = ins("CMP", Operation::Compare(Reg::A), Mode::IndirectY);
    table[0xD5] = ins("CMP", Operation::Compare(Reg::A), Mode::ZeroPageX);
    table[0xD6] = ins("DEC", Operation::Modify(AluOp::Dec), Mode::ZeroPageX);
    table[0xD8] = ins(
        "CLD",
        Operation::SetFlag(Flag::Decimal, false),
        Mode::Implied,
    );
    table[0xD9] = ins("CMP", Operation::Compare(Reg::A), Mode::AbsoluteY);
    table[0xDD] = ins("CMP", Operation::Compare(Reg::A), Mode::AbsoluteX);
    table[0xDE] = ins("DEC", Operation::Modify(AluOp::Dec), Mode::AbsoluteX);
    table[0xE0] = ins("CPX", Operation::Compare(Reg::X), Mode::Immediate);
    table[0xE1] = ins("SBC", Operation::Alu(AluOp::Sbc), Mode::IndirectX);
    table[0xE4] = ins("CPX", Operation::Compare(Reg::X), Mode::ZeroPage);
    table[0xE5] = ins("SBC", Operation::Alu(AluOp::Sbc), Mode::ZeroPage);
    table[0xE6] = ins("INC", Operation::Modify(AluOp::Inc), Mode::ZeroPage);
    table[0xE8] = ins("INX", Operation::Increment(Reg::X), Mode::Implied);
    table[0xE9] = ins("SBC", Operation::Alu(AluOp::Sbc), Mode::Immediate);
    table[0xEA] = ins("NOP", Operation::Nop, Mode::Implied);
    table[0xEC] = ins("CPX", Operation::Compare(Reg::X), Mode::Absolute);
    table[0xED] = ins("SBC", Operation::Alu(AluOp::Sbc), Mode::Absolute);
    table[0xEE] = ins("INC", Operation::Modify(AluOp::Inc), Mode::Absolute);
    table[0xF0] = ins("BEQ", Operation::Branch(Flag::Zero, true), Mode::Relative);
    table[0xF1] = ins("SBC", Operation::Alu(AluOp::Sbc), Mode::IndirectY);
    table[0xF5] = ins("SBC", Operation::Alu(AluOp::Sbc), Mode::ZeroPageX);
    table[0xF6] = ins("INC", Operation::Modify(AluOp::Inc), Mode::ZeroPageX);
    table[0xF8] = ins(
        "SED",
        Operation::SetFlag(Flag::Decimal, true),
        Mode::Implied,
    );
    table[0xF9] = ins("SBC", Operation::Alu(AluOp::Sbc), Mode::AbsoluteY);
    table[0xFD] = ins("SBC", Operation::Alu(AluOp::Sbc), Mode::AbsoluteX);
    table[0xFE] = ins("INC", Operation::Modify(AluOp::Inc), Mode::AbsoluteX);
    table
};

const fn ins(mnemonic: &'static str, op: Operation, mode: Mode) -> Option<Instruction> {
    Some(Instruction { mnemonic, op, mode })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accumulator_group_follows_the_opcode_pattern() {
        let ops = [
            (0x00, "ORA", Operation::Alu(AluOp::Ora)),
            (0x20, "AND", Operation::Alu(AluOp::And)),
            (0x40, "EOR", Operation::Alu(AluOp::Eor)),
            (0x60, "ADC", Operation::Alu(AluOp::Adc)),
            (0xA0, "LDA", Operation::Load(Reg::A)),
            (0xC0, "CMP", Operation::Compare(Reg::A)),
            (0xE0, "SBC", Operation::Alu(AluOp::Sbc)),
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

        for (base, mnemonic, op) in ops {
            for (offset, mode) in modes {
                let opcode: usize = base + offset;
                let expected = Instruction { mnemonic, op, mode };
                assert_eq!(OPCODES[opcode], Some(expected), "opcode {opcode:#04x}");
            }
        }
    }

    #[test]
    fn modify_group_follows_the_opcode_pattern() {
        let ops = [
            (0x00, "ASL", AluOp::Asl),
            (0x20, "ROL", AluOp::Rol),
            (0x40, "LSR", AluOp::Lsr),
            (0x60, "ROR", AluOp::Ror),
            (0xC0, "DEC", AluOp::Dec),
            (0xE0, "INC", AluOp::Inc),
        ];
        let modes = [
            (0x06, Mode::ZeroPage),
            (0x16, Mode::ZeroPageX),
            (0x0E, Mode::Absolute),
            (0x1E, Mode::AbsoluteX),
        ];

        for (base, mnemonic, op) in ops {
            for (offset, mode) in modes {
                let opcode: usize = base + offset;
                let expected = Instruction {
                    mnemonic,
                    op: Operation::Modify(op),
                    mode,
                };
                assert_eq!(OPCODES[opcode], Some(expected), "opcode {opcode:#04x}");
            }
        }
    }

    #[test]
    fn table_holds_every_documented_opcode() {
        assert_eq!(OPCODES.iter().flatten().count(), 151);
    }
}
