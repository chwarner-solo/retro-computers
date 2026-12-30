use crate::Bus;

pub struct MemoryMap {
    ram: [u8; 0x8000], // $0000-$7FFF
    rom: [u8; 0x4000], // $C000-$FFFF
}

impl MemoryMap {
    pub fn new(rom: [u8; 0x4000]) -> Self {
        Self {
            ram: [0; 0x8000],
            rom,
        }
    }
}

impl Bus for MemoryMap {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.ram[usize::from(addr)],
            0xC000..=0xFFFF => self.rom[usize::from(addr - 0xC000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, value: u8) {
        if addr < 0x8000 {
            self.ram[usize::from(addr)] = value;
        }
    }

    fn peek(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.ram[usize::from(addr)],
            0xC000..=0xFFFF => self.rom[usize::from(addr - 0xC000)],
            _ => 0xFF,
        }
    }
}
