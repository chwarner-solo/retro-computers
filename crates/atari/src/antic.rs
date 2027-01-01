const CYCLES_PER_LINE: u16 = 114;
const LINES_PER_FRAME: u16 = 262; // NTSC
const VBLANK_LINE: u16 = 248;
const NMI_VBI: u8 = 0x40;

#[derive(Default)]
pub(crate) struct Antic {
    cycle: u16,
    line: u16,
    nmi_enable: u8,
    nmi_status: u8,
}

impl Antic {
    pub(crate) fn nmi(&self) -> bool {
        (self.nmi_status & self.nmi_enable) != 0
    }

    pub(crate) fn tick(&mut self) {
        self.cycle += 1;
        if self.cycle == CYCLES_PER_LINE {
            self.cycle = 0;
            self.line = (self.line + 1) % LINES_PER_FRAME;
            if self.line == VBLANK_LINE && self.nmi_enable & NMI_VBI != 0 {
                self.nmi_status |= NMI_VBI;
            }
        }
    }

    pub(crate) fn read(&self, addr: u16) -> u8 {
        match addr & 0x0F {
            0x0B => (self.line >> 1) as u8, // VCOUNT
            0x0F => self.nmi_status,
            _ => 0xFF,
        }
    }

    pub(crate) fn write(&mut self, addr: u16, value: u8) {
        match addr & 0x0F {
            0x0E => self.nmi_enable = value,
            0x0F => self.nmi_status = 0,
            _ => {}
        }
    }
}
