use std::collections::BTreeSet;

use crate::{Board, Progress};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    Budget,
    Halted,
    Breakpoint(u16),
}

pub fn step<B: Board>(board: &mut B) -> B::Snapshot {
    while matches!(board.clock(), Progress::Busy) {}
    board.inspect()
}

pub fn run<B: Board>(board: &mut B, cycles: u32, breakpoints: &BTreeSet<u16>) -> Stop {
    for _ in 0..cycles {
        match board.clock() {
            Progress::Halted => return Stop::Halted,
            Progress::Fetch(addr) if breakpoints.contains(&addr) => {
                return Stop::Breakpoint(addr);
            }
            _ => {}
        }
    }

    Stop::Budget
}
