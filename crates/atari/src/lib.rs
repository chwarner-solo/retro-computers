use board::Bus;

enum Region {
    Ram,
    Os,
    Io,
}

fn region(addr: u16) -> Region {
    match addr {
        0xC000..=0xCFFF | 0xD800..=0xFFFF => Region::Os,
        0xD000..=0xD7FF => Region::Io,
        _ => Region::Ram,
    }
}

pub struct Atari130Xe {
    ram: Vec<u8>,
    os: Vec<u8>,
}

impl Atari130Xe {
    pub fn new(os: Vec<u8>) -> Self {
        assert_eq!(os.len(), 0x4000, "OS ROM must be 16K");
        Self {
            ram: vec![0; 0x1_0000],
            os,
        }
    }
}

impl Bus for Atari130Xe {
    fn read(&mut self, addr: u16) -> u8 {
        self.peek(addr)
    }

    fn write(&mut self, addr: u16, value: u8) {
        if let Region::Ram = region(addr) {
            self.ram[usize::from(addr)] = value;
        }
    }

    fn peek(&self, addr: u16) -> u8 {
        match region(addr) {
            Region::Ram => self.ram[usize::from(addr)],
            Region::Os => self.os[usize::from(addr - 0xC000)],
            Region::Io => 0xFF,
        }
    }
}
