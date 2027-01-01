#[derive(Default)]
pub(crate) struct Gtia {
    colpf: [u8; 4], // $D016..=$D019
    colbk: u8,      // $D01A
    prior: u8,      // $D01B
}

impl Gtia {
    pub(crate) fn colbk(&self) -> u8 {
        self.colbk
    }

    pub(crate) fn colpf1(&self) -> u8 {
        self.colpf[1]
    }

    pub(crate) fn colpf2(&self) -> u8 {
        self.colpf[2]
    }

    pub(crate) fn read(&self, addr: u16) -> u8 {
        match addr & 0x1F {
            0x14 => 0x0F,
            _ => 0xFF,
        }
    }

    pub(crate) fn write(&mut self, addr: u16, value: u8) {
        match addr & 0x1F {
            0x16..=0x19 => self.colpf[usize::from(addr & 0x1F) - 0x16] = value & 0xFE,
            0x1A => self.colbk = value & 0xFE,
            0x1B => self.prior = value,
            _ => {}
        }
    }
}
