#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Operation {
    Lda,
    Ldx,
    Ldy,
    Sta,
    Stx,
    Sty,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Immediate,
    ZeroPage,
    ZeroPageX,
    ZeroPageY,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Instruction {
    pub op: Operation,
    pub mode: Mode,
}

pub(crate) const OPCODES: [Option<Instruction>; 256] = {
    let mut table = [None; 256];
    table[0xA9] = Some(Instruction {
        op: Operation::Lda,
        mode: Mode::Immediate,
    });
    table[0xA5] = Some(Instruction {
        op: Operation::Lda,
        mode: Mode::ZeroPage,
    });
    table[0xB5] = Some(Instruction {
        op: Operation::Lda,
        mode: Mode::ZeroPageX,
    });
    table[0xA6] = Some(Instruction {
        op: Operation::Ldx,
        mode: Mode::ZeroPage,
    });
    table[0xA2] = Some(Instruction {
        op: Operation::Ldx,
        mode: Mode::Immediate,
    });
    table[0xA0] = Some(Instruction {
        op: Operation::Ldy,
        mode: Mode::Immediate,
    });
    table[0xA4] = Some(Instruction {
        op: Operation::Ldy,
        mode: Mode::ZeroPage,
    });
    table[0xB4] = Some(Instruction {
        op: Operation::Ldy,
        mode: Mode::ZeroPageX,
    });
    table[0xB6] = Some(Instruction {
        op: Operation::Ldx,
        mode: Mode::ZeroPageY,
    });
    table[0x95] = Some(Instruction {
        op: Operation::Sta,
        mode: Mode::ZeroPageX,
    });
    table[0x84] = Some(Instruction {
        op: Operation::Sty,
        mode: Mode::ZeroPage,
    });
    table[0x94] = Some(Instruction {
        op: Operation::Sty,
        mode: Mode::ZeroPageX,
    });
    table[0x85] = Some(Instruction {
        op: Operation::Sta,
        mode: Mode::ZeroPage,
    });
    table[0x86] = Some(Instruction {
        op: Operation::Stx,
        mode: Mode::ZeroPage,
    });
    table[0x96] = Some(Instruction {
        op: Operation::Stx,
        mode: Mode::ZeroPageY,
    });
    table
};
