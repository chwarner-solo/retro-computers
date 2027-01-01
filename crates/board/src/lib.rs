mod debugger;
mod flat_ram;
mod machine;
mod memory_map;
mod runner;

pub use debugger::{Command, Debugger, Event};
pub use flat_ram::FlatRam;
pub use machine::Machine;
pub use memory_map::MemoryMap;
pub use runner::{Stop, run};

use core::fmt::Display;

pub trait Bus {
    fn read(&mut self, addr: u16) -> u8;
    fn write(&mut self, addr: u16, value: u8);
    fn peek(&self, addr: u16) -> u8;
    fn tick(&mut self) {}
    fn lines(&self) -> Lines {
        Lines::default()
    }
}

pub enum Progress {
    Busy,
    Fetch(u16),
    Halted,
}

pub trait Board {
    type Snapshot: Copy;
    type Line: Display;
    fn clock(&mut self) -> Progress;
    fn inspect(&self) -> Self::Snapshot;
    fn next_instruction(&self) -> Self::Line;
    fn peek(&self, addr: u16) -> u8;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lines {
    pub irq: bool,
    pub nmi: bool,
}
