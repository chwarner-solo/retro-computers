#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Input {
    /// Answer to the previous tick's read.
    pub data: u8,
    pub irq: bool,
    pub nmi: bool,
    pub rdy_low: bool,
}

impl Input {
    pub const fn data(data: u8) -> Self {
        Self {
            data,
            irq: false,
            nmi: false,
            rdy_low: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Read,
    Write(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BusCycle {
    pub addr: u16,
    pub op: Op,
    pub sync: bool,
}

impl BusCycle {
    pub const fn read(addr: u16) -> Self {
        Self {
            addr,
            op: Op::Read,
            sync: false,
        }
    }

    pub const fn fetch(addr: u16) -> Self {
        Self {
            addr,
            op: Op::Read,
            sync: true,
        }
    }

    pub const fn write(addr: u16, value: u8) -> Self {
        Self {
            addr,
            op: Op::Write(value),
            sync: false,
        }
    }
}
