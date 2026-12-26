#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Operation {
    Lda,
    Ldx,
    Ldy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Immediate,
    ZeroPage,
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
    table[0xA2] = Some(Instruction {
        op: Operation::Ldx,
        mode: Mode::Immediate,
    });
    table[0xA0] = Some(Instruction {
        op: Operation::Ldy,
        mode: Mode::Immediate,
    });

    table
};
