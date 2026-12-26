#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Operation {
    Lda,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Immediate,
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

    table
};
