use chip::Processor;
use mos6502::{BusCycle, Cpu, Input, Op};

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

    pub fn bus_mut(&mut self) -> &mut B {
        &mut self.bus
    }

    pub fn tick(&mut self) -> BusCycle {
        let (cpu, cycle) = self.cpu.tick(Input::data(self.data));
        self.cpu = cpu;

        match cycle.op {
            Op::Read => self.data = self.bus.read(cycle.addr),
            Op::Write(value) => self.bus.write(cycle.addr, value),
        }

        cycle
    }
}
