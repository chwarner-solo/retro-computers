const IRQ_XMTDON: u8 = 0x08;
const IRQ_SEROUT: u8 = 0x10;
const SEROUT_READY_CYCLES: u16 = 80;
const SEROUT_DONE_CYCLES: u16 = 932;

pub(crate) struct Pokey {
    irq_enable: u8,
    irq_status: u8, // active-low: 0 = pending, 1 = clear
    serout_cycles: Option<u16>,
    xmtdon_cycles: Option<u16>,
}

impl Default for Pokey {
    fn default() -> Self {
        Self {
            irq_enable: 0,
            irq_status: 0xFF,
            serout_cycles: None,
            xmtdon_cycles: None,
        }
    }
}

impl Pokey {
    pub(crate) fn irq(&self) -> bool {
        (self.irq_enable & !self.irq_status) != 0
    }

    pub(crate) fn tick(&mut self) {
        if let Some(remaining) = self.serout_cycles.as_mut() {
            *remaining -= 1;
            if *remaining == 0 {
                self.serout_cycles = None;
                self.irq_status &= !(self.irq_enable & IRQ_SEROUT);
            }
        }
        if let Some(remaining) = self.xmtdon_cycles.as_mut() {
            *remaining -= 1;
            if *remaining == 0 {
                self.xmtdon_cycles = None;
                self.irq_status &= !(self.irq_enable & IRQ_XMTDON);
            }
        }
    }

    pub(crate) fn read(&self, addr: u16) -> u8 {
        match addr & 0x0F {
            0x0E => self.irq_status,
            _ => 0xFF,
        }
    }

    pub(crate) fn write(&mut self, addr: u16, value: u8) {
        match addr & 0x0F {
            0x0D => {
                self.serout_cycles = Some(SEROUT_READY_CYCLES);
                self.xmtdon_cycles = Some(SEROUT_DONE_CYCLES);
            } // SEROUT
            0x0E => {
                self.irq_enable = value;
                self.irq_status |= !value;
            }
            _ => {}
        }
    }
}
