use crate::decode::Flag;

const ZERO: u8 = 0x02;
const NEGATIVE: u8 = 0x80;
const CARRY: u8 = 0x01;
const OVERFLOW: u8 = 0x40;
const INTERRUPT_DISABLE: u8 = 0x04;
const DECIMAL: u8 = 0x08;

const fn mask(flag: Flag) -> u8 {
    match flag {
        Flag::Carry => 0x01,
        Flag::Zero => 0x02,
        Flag::InterruptDisable => 0x04,
        Flag::Decimal => 0x08,
        Flag::Overflow => 0x40,
        Flag::Negative => 0x80,
    }
}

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

    pub(super) const fn overflow(self) -> bool {
        self.0 & OVERFLOW != 0
    }

    pub(super) const fn decimal(self) -> bool {
        self.0 & DECIMAL != 0
    }

    pub(super) const fn interrupt_disable(self) -> bool {
        self.0 & INTERRUPT_DISABLE != 0
    }

    #[must_use]
    pub(super) const fn with_nz(self, value: u8) -> Self {
        let cleared = self.0 & !(ZERO | NEGATIVE);
        let zero = if value == 0 { ZERO } else { 0 };
        Self(cleared | zero | (value & NEGATIVE))
    }

    pub(super) const fn with_carry(self, on: bool) -> Self {
        self.with_bit(CARRY, on)
    }

    pub(super) const fn with_overflow(self, on: bool) -> Self {
        self.with_bit(OVERFLOW, on)
    }

    pub(super) const fn with_interrupt_disable(self, on: bool) -> Self {
        self.with_bit(INTERRUPT_DISABLE, on)
    }

    pub(super) const fn pushed(self) -> u8 {
        self.0 | 0x30
    }

    pub(super) const fn pulled(value: u8) -> Self {
        Self(value & !0x30)
    }
    pub(super) const fn is_set(self, flag: Flag) -> bool {
        self.0 & mask(flag) != 0
    }

    pub(super) const fn with(self, flag: Flag, on: bool) -> Self {
        if on {
            Self(self.0 | mask(flag))
        } else {
            Self(self.0 & !mask(flag))
        }
    }

    const fn with_bit(self, mask: u8, on: bool) -> Self {
        let cleared = self.0 & !mask;
        Self(if on { cleared | mask } else { cleared })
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

    #[test]
    fn with_overflow_changes_only_the_overflow_bit() {
        let set = Status::default().with_carry(true).with_overflow(true);
        assert!(set.overflow());
        assert!(set.carry());

        let cleared = set.with_overflow(false);
        assert!(!cleared.overflow());
        assert!(cleared.carry());
    }
}
