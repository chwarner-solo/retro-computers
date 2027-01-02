mod antic;
mod gtia;
mod pia;
mod pokey;

use antic::Antic;
use board::{Bus, Lines};
use gtia::Gtia;
use pia::Pia;
use pokey::Pokey;

enum Region {
    Ram,
    Os,
    Io,
    Basic,
    SelfTest,
}

fn region(addr: u16, portb: u8) -> Region {
    match addr {
        0xA000..=0xBFFF if portb & 0x02 == 0 => Region::Basic,
        0xC000..=0xCFFF | 0xD800..=0xFFFF if portb & 0x01 != 0 => Region::Os,
        0x5000..=0x57FF if portb & 0x81 == 0x01 => Region::SelfTest, // bit 7 cleared, OS in
        0xD000..=0xD7FF => Region::Io,
        _ => Region::Ram,
    }
}

pub struct Atari130Xe {
    ram: Vec<u8>,
    os: Vec<u8>,
    basic: Vec<u8>,
    pia: Pia,
    antic: Antic,
    pokey: Pokey,
    gtia: Gtia,
}

impl Atari130Xe {
    pub fn new(os: Vec<u8>, basic: Vec<u8>) -> Self {
        assert_eq!(os.len(), 0x4000, "OS ROM must be 16K");
        assert_eq!(basic.len(), 0x2000, "BASIC ROM must be 8K");
        Self {
            ram: vec![0; 0x1_0000],
            pia: Pia::default(),
            antic: Antic::default(),
            pokey: Pokey::default(),
            gtia: Gtia::default(),
            basic,
            os,
        }
    }
    pub fn frame(&self) -> &[u8] {
        self.antic.frame()
    }

    pub fn key_down(&mut self, code: u8) {
        self.pokey.key_down(code);
    }

    pub fn key_up(&mut self) {
        self.pokey.key_up();
    }
}

impl Bus for Atari130Xe {
    fn read(&mut self, addr: u16) -> u8 {
        self.peek(addr)
    }

    fn write(&mut self, addr: u16, value: u8) {
        match region(addr, self.pia.port_b()) {
            Region::Ram => self.ram[usize::from(addr)] = value,
            Region::Io => match addr >> 8 {
                0xD0 => self.gtia.write(addr, value),
                0xD2 => self.pokey.write(addr, value),
                0xD3 => self.pia.write(addr, value),
                0xD4 => self.antic.write(addr, value),
                _ => {}
            },
            _ => {}
        }
    }

    fn peek(&self, addr: u16) -> u8 {
        match region(addr, self.pia.port_b()) {
            Region::Basic => self.basic[usize::from(addr - 0xA000)],
            Region::Ram => self.ram[usize::from(addr)],
            Region::Os => self.os[usize::from(addr - 0xC000)],
            Region::SelfTest => self.os[usize::from(addr - 0x4000)], // $5000 -> ROM offset $1000
            Region::Io => match addr >> 8 {
                0xD0 => self.gtia.read(addr),
                0xD2 => self.pokey.read(addr),
                0xD3 => self.pia.read(addr),
                0xD4 => self.antic.read(addr),
                _ => 0xFF,
            },
        }
    }

    fn tick(&mut self) {
        self.antic.tick(&self.ram, &self.os, &self.gtia);
        self.pokey.tick();
    }

    fn lines(&self) -> Lines {
        Lines {
            irq: self.pokey.irq(),
            nmi: self.antic.nmi(),
        }
    }
}
