use crate::{Board, Progress};

pub struct Debugger<B: Board> {
    board: B,
}

impl<B: Board> Debugger<B> {
    pub fn new(board: B) -> Self {
        Self { board }
    }

    pub fn step(&mut self) -> B::Snapshot {
        while matches!(self.board.clock(), Progress::Busy) {}
        self.board.inspect()
    }
}
