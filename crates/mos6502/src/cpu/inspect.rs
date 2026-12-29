use super::{Cpu, Step};
use chip::Inspect;
use core::fmt;

const FLAGS: [(u8, char); 8] = [
    (0x80, 'N'),
    (0x40, 'V'),
    (0x00, '-'),
    (0x00, '-'),
    (0x08, 'D'),
    (0x04, 'I'),
    (0x02, 'Z'),
    (0x01, 'C'),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Snapshot {
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub s: u8,
    pub p: u8,
    pub pc: u16,
    pub irq_due: bool,
    pub nmi_line: bool,
    pub nmi_pending: bool,
    pub jammed: bool,
}

impl Inspect for Cpu {
    type Snapshot = Snapshot;

    fn inspect(&self) -> Snapshot {
        Snapshot {
            a: self.a,
            x: self.x,
            y: self.y,
            s: self.s,
            p: self.p.pushed(),
            pc: self.pc,
            irq_due: self.irq_due,
            nmi_line: self.nmi_line,
            nmi_pending: self.nmi_pending,
            jammed: matches!(self.step, Step::Jammed { .. }),
        }
    }
}

impl fmt::Display for Snapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "PC:{:04X} A:{:02X} X:{:02X} Y:{:02X} S:{:02X} P:",
            self.pc, self.a, self.x, self.y, self.s
        )?;

        for (mask, name) in FLAGS {
            let shown = match mask {
                0 => '-',
                m if self.p & m != 0 => name,
                _ => '.',
            };
            write!(f, "{shown}")?;
        }

        write!(
            f,
            " IRQ:{} NMI:{}/{}",
            u8::from(self.irq_due),
            u8::from(self.nmi_line),
            u8::from(self.nmi_pending),
        )?;

        if self.jammed {
            f.write_str(" JAM")?;
        }
        Ok(())
    }
}
