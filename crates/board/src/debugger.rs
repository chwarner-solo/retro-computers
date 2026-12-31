use std::collections::BTreeSet;

use crate::{Board, Progress};

pub struct Debugger<B: Board> {
    board: B,
    breakpoints: BTreeSet<u16>,
}

#[derive(Debug, Clone, Copy)]
pub enum Command {
    Step,
    Run { cycles: u32 },
    Break(u16),
}

#[derive(Debug)]
pub enum Event<S> {
    Stopped(S),
    Running,
    BreakSet(u16),
}

impl<B: Board> Debugger<B> {
    pub fn new(board: B) -> Self {
        Self {
            board,
            breakpoints: BTreeSet::new(),
        }
    }

    pub fn step(&mut self) -> B::Snapshot {
        while matches!(self.board.clock(), Progress::Busy) {}
        self.board.inspect()
    }

    pub fn handle(&mut self, command: Command) -> Event<B::Snapshot> {
        match command {
            Command::Step => Event::Stopped(self.step()),
            Command::Run { cycles } => self.run(cycles),
            Command::Break(addr) => {
                self.breakpoints.insert(addr);
                Event::BreakSet(addr)
            }
        }
    }

    fn run(&mut self, cycles: u32) -> Event<B::Snapshot> {
        for _ in 0..cycles {
            match self.board.clock() {
                Progress::Halted => return Event::Stopped(self.board.inspect()),
                Progress::Fetch(addr) if self.breakpoints.contains(&addr) => {
                    return Event::Stopped(self.board.inspect());
                }
                _ => {}
            }
        }

        Event::Running
    }

    pub fn next_instruction(&self) -> B::Line {
        self.board.next_instruction()
    }

    pub fn peek(&self, addr: u16) -> u8 {
        self.board.peek(addr)
    }
}
