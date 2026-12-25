use chip::Processor;

use crate::pins::{BusCycle, Input};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    ResetLo,
    ResetHi,
    LoadVector { lo: u8 },
    Decode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cpu {
    pc: u16,
    step: Step,
}

impl Cpu {
    pub fn reset() -> Self {
        Self {
            pc: 0,
            step: Step::ResetLo,
        }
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
            _ => todo!(),
        }
    }
}
