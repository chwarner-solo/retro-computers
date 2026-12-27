const ZERO: u8 = 0x02;
const NEGATIVE: u8 = 0x80;
const CARRY: u8 = 0x01;

/// The 6502 process status register (P)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Status(u8);

impl Status {
    pub(super) const fn zero(self) -> bool {
        self.0 & ZERO != 0
    }

    pub(super) const fn negative(self) -> bool {
        self.0 & NEGATIVE != 0
    }

    pub(super) const fn carry(self) -> bool {
        self.0 & CARRY != 0
    }

    #[must_use]
    pub(super) const fn with_nz(self, value: u8) -> Self {
        let cleared = self.0 & !(ZERO | NEGATIVE);
        let zero = if value == 0 { ZERO } else { 0 };
        Self(cleared | zero | (value & NEGATIVE))
    }

    pub(super) const fn with_carry(self, on: bool) -> Self {
        let cleared = self.0 & !CARRY;
        Self(if on { cleared | CARRY } else { cleared })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_nz_replaces_old_flags_and_keeps_the_rest() {
        let carry = Status(0x01);

        let status = carry.with_nz(0x00).with_nz(0x80);

        assert_eq!(status, Status(0x81));
    }

    #[test]
    fn with_carry_changes_only_the_carry_bit() {
        let set = Status::default().with_nz(0x80).with_carry(true);
        assert!(set.carry());
        assert!(set.negative());

        let cleared = set.with_carry(false);
        assert!(!cleared.carry());
        assert!(cleared.negative());
    }
}
