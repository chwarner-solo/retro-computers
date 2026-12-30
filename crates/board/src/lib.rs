mod debugger;
mod flat_ram;
mod machine;
mod memory_map;

pub use debugger::{Command, Debugger, Event};
pub use flat_ram::FlatRam;
pub use machine::Machine;
pub use memory_map::MemoryMap;

pub trait Bus {
    fn read(&mut self, addr: u16) -> u8;
    fn write(&mut self, addr: u16, value: u8);
}

pub enum Progress {
    Busy,
    Fetch(u16),
    Halted,
}

pub trait Board {
    type Snapshot: Copy;
    fn clock(&mut self) -> Progress;
    fn inspect(&self) -> Self::Snapshot;
}
