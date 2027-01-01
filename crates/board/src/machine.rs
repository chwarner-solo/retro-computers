use crate::{Board, Progress};
use chip::{Inspect, Processor};
use mos6502::{BusCycle, Cpu, Input, Line, Op, Snapshot, disassemble};

use crate::Bus;

pub struct Machine<B: Bus> {
    cpu: Cpu,
    bus: B,
    data: u8,
}

impl<B: Bus> Machine<B> {
    pub fn new(bus: B) -> Self {
        Self {
            cpu: Cpu::reset(),
            bus,
            data: 0,
        }
    }

    pub fn bus(&self) -> &B {
        &self.bus
    }

    pub fn bus_mut(&mut self) -> &mut B {
        &mut self.bus
    }

    pub fn tick(&mut self) -> BusCycle {
        let lines = self.bus.lines();
        let input = Input {
            irq: lines.irq,
            nmi: lines.nmi,
            ..Input::data(self.data)
        };
        let (cpu, cycle) = self.cpu.tick(input);
        self.cpu = cpu;

        match cycle.op {
            Op::Read => self.data = self.bus.read(cycle.addr),
            Op::Write(value) => self.bus.write(cycle.addr, value),
        }

        self.bus.tick();

        cycle
    }
}

impl<B: Bus> Board for Machine<B> {
    type Snapshot = Snapshot;
    type Line = Line;

    fn clock(&mut self) -> Progress {
        let cycle = self.tick();
        if self.cpu.inspect().jammed {
            Progress::Halted
        } else if cycle.sync {
            Progress::Fetch(cycle.addr)
        } else {
            Progress::Busy
        }
    }

    fn inspect(&self) -> Snapshot {
        self.cpu.inspect()
    }

    fn next_instruction(&self) -> Self::Line {
        let pc = self.cpu.inspect().pc;
        let bytes = [0, 1, 2].map(|i| self.bus.peek(pc.wrapping_add(i)));
        disassemble(bytes, pc)
    }
    fn peek(&self, addr: u16) -> u8 {
        self.bus.peek(addr)
    }
}
