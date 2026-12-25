#![no_std]
#![forbid(unsafe_code)]

pub trait Processor: Copy {
    type Input: Copy;
    type Output: Copy;

    #[must_use]
    fn tick(self, input: Self::Input) -> (Self, Self::Output);
}
