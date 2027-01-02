use crate::gtia::Gtia;

const CYCLES_PER_LINE: u16 = 114;
const LINES_PER_FRAME: u16 = 262; // NTSC
const VBLANK_LINE: u16 = 248;

pub const SCREEN_WIDTH: usize = 320;
pub const SCREEN_HEIGHT: usize = 240;
const MODE2_COLS: usize = 40;

const DMACTL_DL_DMA: u8 = 0x20;
const CHACTL_INVERSE: u8 = 0x02;
const NMI_VBI: u8 = 0x40;
const NMI_DLI: u8 = 0x80;

pub(crate) struct Antic {
    cycle: u16,
    line: u16,
    nmi_enable: u8,
    nmi_status: u8,
    dmactl: u8,
    chactl: u8,
    chbase: u8,
    dlist_addr: u16,
    mem_addr: u16,
    row_mode: u8,
    row_line: u8,
    row_lines_left: u8,
    row_dli: bool,
    waiting_vblank: bool,
    frame: Vec<u8>,
}

impl Default for Antic {
    fn default() -> Self {
        Self {
            cycle: 0,
            line: 0,
            nmi_enable: 0,
            nmi_status: 0,
            dmactl: 0,
            chactl: 0,
            chbase: 0,
            dlist_addr: 0,
            mem_addr: 0,
            row_mode: 0,
            row_line: 0,
            row_lines_left: 0,
            row_dli: false,
            waiting_vblank: false,
            frame: vec![0; SCREEN_WIDTH * SCREEN_HEIGHT],
        }
    }
}

fn read_mem(addr: u16, ram: &[u8], os: &[u8]) -> u8 {
    match addr {
        0xC000..=0xCFFF | 0xD800..=0x0FFFF => os[usize::from(addr - 0xC000)],
        _ => ram[usize::from(addr)],
    }
}

impl Antic {
    pub(crate) fn nmi(&self) -> bool {
        (self.nmi_status & self.nmi_enable) != 0
    }

    pub(crate) fn frame(&self) -> &[u8] {
        &self.frame
    }

    pub(crate) fn tick(&mut self, ram: &[u8], os: &[u8], gtia: &Gtia) {
        self.cycle += 1;
        if self.cycle < CYCLES_PER_LINE {
            return;
        }
        self.cycle = 0;
        let finished_line = self.line;
        self.line = (self.line + 1) % LINES_PER_FRAME;

        if self.line == 0 {
            self.waiting_vblank = false;
            self.row_lines_left = 0;
            self.row_dli = false;
        }

        if self.line == VBLANK_LINE && self.nmi_enable & NMI_VBI != 0 {
            self.nmi_status |= NMI_VBI;
        }

        if self.dmactl & DMACTL_DL_DMA == 0 || self.waiting_vblank {
            return;
        }

        if self.row_lines_left == 0 {
            self.fetch_instruction(ram);
        }

        if self.row_lines_left > 0 {
            if usize::from(finished_line) < SCREEN_HEIGHT {
                if self.row_mode == 0x02 {
                    self.render_mode2_line(usize::from(finished_line), ram, os, gtia);
                } else {
                    let row_start = usize::from(finished_line) * SCREEN_WIDTH;
                    self.frame[row_start..row_start + SCREEN_WIDTH].fill(gtia.colbk());
                }
            }

            self.row_line += 1;
            self.row_lines_left -= 1;

            if self.row_lines_left == 0 {
                if self.row_mode == 0x02 {
                    self.mem_addr = self.mem_addr.wrapping_add(MODE2_COLS as u16);
                }
                if self.row_dli && self.nmi_enable & NMI_DLI != 0 {
                    self.nmi_status |= NMI_DLI;
                }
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
            0x00 => self.dmactl = value,
            0x01 => self.chactl = value,
            0x02 => self.dlist_addr = (self.dlist_addr & 0xFF00) | u16::from(value),
            0x03 => self.dlist_addr = (self.dlist_addr & 0x00FF) | (u16::from(value) << 8),
            0x09 => self.chbase = value,
            0x0E => self.nmi_enable = value,
            0x0F => self.nmi_status = 0,
            _ => {}
        }
    }

    fn fetch_byte(&mut self, ram: &[u8]) -> u8 {
        let value = ram[usize::from(self.dlist_addr)];
        self.dlist_addr = self.dlist_addr.wrapping_add(1);
        value
    }

    fn fetch_word(&mut self, ram: &[u8]) -> u16 {
        let lo = u16::from(self.fetch_byte(ram));
        let hi = u16::from(self.fetch_byte(ram));
        lo | (hi << 8)
    }

    fn fetch_instruction(&mut self, ram: &[u8]) {
        let instr = self.fetch_byte(ram);
        self.row_dli = instr & 0x80 != 0;
        self.row_mode = instr & 0x0F;
        self.row_line = 0;

        match self.row_mode {
            0x00 => {
                self.row_lines_left = ((instr >> 4) & 0x07) + 1;
            }
            0x01 => {
                self.dlist_addr = self.fetch_word(ram);
                self.row_lines_left = 0;
                if instr & 0x40 != 0 {
                    // JVB: wait until next frame
                    self.waiting_vblank = true;
                }
            }
            0x02 => {
                if instr & 0x40 != 0 {
                    // LMS: load screen memory address
                    self.mem_addr = self.fetch_word(ram);
                }
                self.row_lines_left = 8;
            }
            _ => {
                self.row_lines_left = 1;
            }
        }
    }

    fn render_mode2_line(&mut self, y: usize, ram: &[u8], os: &[u8], gtia: &Gtia) {
        let charset_base = u16::from(self.chbase & 0xFC) << 8;
        let invert_enabled = self.chactl & CHACTL_INVERSE != 0;
        let row_start = y * SCREEN_WIDTH;
        let bg = gtia.colpf2();
        let fg = (bg & 0xF0) | (gtia.colpf1() & 0x0E);

        for col in 00..MODE2_COLS {
            let code = ram[usize::from(self.mem_addr.wrapping_add(col as u16))];
            let ch = u16::from(code & 0x7F);
            let mut bits = read_mem(
                charset_base.wrapping_add(ch * 8 + u16::from(self.row_line)),
                ram,
                os,
            );
            if invert_enabled && code & 0x80 != 0 {
                bits = !bits;
            }
            let px_start = row_start + col * 8;
            for bit in 0..8 {
                self.frame[px_start + bit] = if bits >> (7 - bit) & 1 != 0 { fg } else { bg };
            }
        }
    }
}
