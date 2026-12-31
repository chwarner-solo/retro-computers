use board::{Board, Bus, FlatRam, Lines, Machine};

struct TestBus {
    ram: FlatRam,
    lines: Lines,
    timer: Option<u32>,
}

impl Bus for TestBus {
    fn read(&mut self, addr: u16) -> u8 {
        self.ram.read(addr)
    }

    fn write(&mut self, addr: u16, value: u8) {
        if addr == 0xD000 {
            self.lines.irq = false;
        } else {
            self.ram.write(addr, value);
        }
    }

    fn peek(&self, addr: u16) -> u8 {
        self.ram.peek(addr)
    }

    fn lines(&self) -> Lines {
        self.lines
    }

    fn tick(&mut self) {
        match self.timer {
            Some(0) => {
                self.lines.irq = true;
                self.timer = None;
            }
            Some(left) => self.timer = Some(left - 1),
            None => {}
        }
    }
}

fn machine() -> Machine<TestBus> {
    let mut image = vec![0; 0x1_0000];
    let mut load = |at: usize, bytes: &[u8]| image[at..at + bytes.len()].copy_from_slice(bytes);
    load(0x8000, &[0x58, 0x4C, 0x01, 0x80]); // CLI; loop: JMP loop
    load(0x9000, &[0x8D, 0x00, 0xD0, 0xE8, 0x40]); // IRQ: STA $D000; INX; RTI
    load(0xA000, &[0xC8, 0x40]); // NMI: INY; RTI
    load(0xFFFA, &[0x00, 0xA0, 0x00, 0x80, 0x00, 0x90]); // NMI, RESET, IRQ

    let mut machine = Machine::new(TestBus {
        ram: FlatRam::new(image),
        lines: Lines::default(),
        timer: None,
    });
    run(&mut machine); // through reset and into the loop
    machine
}

fn run(machine: &mut Machine<TestBus>) {
    for _ in 0..100 {
        machine.tick();
    }
}

#[test]
fn an_acknowledged_irq_is_serviced_once() {
    let mut m = machine();

    m.bus_mut().lines.irq = true;
    run(&mut m);

    assert_eq!(m.inspect().x, 1);
}

#[test]
fn nmi_fires_once_for_each_edge() {
    let mut m = machine();

    m.bus_mut().lines.nmi = true;
    run(&mut m);
    assert_eq!(m.inspect().y, 1); // still held, no repeat

    m.bus_mut().lines.nmi = false;
    run(&mut m);
    m.bus_mut().lines.nmi = true;
    run(&mut m);
    assert_eq!(m.inspect().y, 2);
}

#[test]
fn a_timer_interrupts_after_its_cycles_have_passed() {
    let mut m = machine();
    m.bus_mut().timer = Some(50);

    for _ in 0..40 {
        m.tick();
    }
    assert_eq!(m.inspect().x, 0); // not yet

    run(&mut m);
    assert_eq!(m.inspect().x, 1);
}
