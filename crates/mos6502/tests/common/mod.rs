use chip::Processor;
use mos6502::{Cpu, Input};

/// A CPU that has just requested its first opcode at $8000.
pub fn booted() -> Cpu {
    let (cpu, _) = Cpu::reset().tick(Input::default());
    let (cpu, _) = cpu.tick(Input::data(0x00));
    let (cpu, _) = cpu.tick(Input::data(0x80));
    cpu
}
