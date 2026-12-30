use core::fmt;

use crate::decode::{Instruction, Mode, OPCODES, Operation, StackOp};

/// One disassembled instruction.
#[derive(Clone, Copy)]
pub struct Line {
    instruction: Option<Instruction>,
    operand: u16, // byte, address, or branch target
    pub len: u8,
}

/// `bytes` are the three bytes starting at `pc`; unused ones are ignored.
#[must_use]
pub fn disassemble(bytes: [u8; 3], pc: u16) -> Line {
    let [opcode, lo, hi] = bytes;
    let instruction = OPCODES[usize::from(opcode)];
    let len = instruction.map_or(1, length);

    let operand = match instruction.map(|i| i.mode) {
        Some(Mode::Relative) => pc.wrapping_add(2).wrapping_add(lo as i8 as u16),
        _ if len == 3 => u16::from_le_bytes([lo, hi]),
        _ => u16::from(lo),
    };

    Line {
        instruction,
        operand,
        len,
    }
}

fn length(instruction: Instruction) -> u8 {
    match instruction.mode {
        Mode::Implied => 1,
        Mode::Stack if matches!(instruction.op, Operation::Stack(StackOp::Call)) => 3,
        Mode::Stack => 1,
        Mode::Immediate
        | Mode::ZeroPage
        | Mode::ZeroPageX
        | Mode::ZeroPageY
        | Mode::IndirectX
        | Mode::IndirectY
        | Mode::Relative => 2,
        Mode::Absolute | Mode::AbsoluteX | Mode::AbsoluteY | Mode::Indirect => 3,
    }
}

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Some(instruction) = self.instruction else {
            return f.write_str("???");
        };
        f.write_str(instruction.mnemonic)?;

        let v = self.operand;
        match instruction.mode {
            Mode::Implied if matches!(instruction.op, Operation::Accumulator(..)) => {
                f.write_str(" A")
            }
            Mode::Implied => Ok(()),
            Mode::Stack if self.len == 3 => write!(f, " ${v:04X}"),
            Mode::Stack => Ok(()),
            Mode::Immediate => write!(f, " #${v:02X}"),
            Mode::ZeroPage => write!(f, " ${v:02X}"),
            Mode::ZeroPageX => write!(f, " ${v:02X},X"),
            Mode::ZeroPageY => write!(f, " ${v:02X},Y"),
            Mode::Absolute | Mode::Relative => write!(f, " ${v:04X}"),
            Mode::AbsoluteX => write!(f, " ${v:04X},X"),
            Mode::AbsoluteY => write!(f, " ${v:04X},Y"),
            Mode::Indirect => write!(f, " (${v:04X})"),
            Mode::IndirectX => write!(f, " (${v:02X},X)"),
            Mode::IndirectY => write!(f, " (${v:02X}),Y"),
        }
    }
}
