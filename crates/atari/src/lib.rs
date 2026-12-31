mod pia;

use board::Bus;
use pia::Pia;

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
}

impl Atari130Xe {
    pub fn new(os: Vec<u8>, basic: Vec<u8>) -> Self {
        assert_eq!(os.len(), 0x4000, "OS ROM must be 16K");
        assert_eq!(basic.len(), 0x2000, "BASIC ROM must be 8K");
        Self {
            ram: vec![0; 0x1_0000],
            pia: Pia::default(),
            basic,
            os,
        }
    }
}

impl Bus for Atari130Xe {
    fn read(&mut self, addr: u16) -> u8 {
        self.peek(addr)
    }

    fn write(&mut self, addr: u16, value: u8) {
        match region(addr, self.pia.port_b()) {
            Region::Ram => self.ram[usize::from(addr)] = value,
            Region::Io if addr >> 8 == 0xD3 => self.pia.write(addr, value),
            _ => {}
        }
    }

    fn peek(&self, addr: u16) -> u8 {
        match region(addr, self.pia.port_b()) {
            Region::Basic => self.basic[usize::from(addr - 0xA000)],
            Region::Ram => self.ram[usize::from(addr)],
            Region::Os => self.os[usize::from(addr - 0xC000)],
            Region::SelfTest => self.os[usize::from(addr - 0x4000)], // $5000 -> ROM offset $1000
            Region::Io if addr >> 8 == 0xD3 => self.pia.read(addr),
            Region::Io => 0xFF,
        }
    }
}
