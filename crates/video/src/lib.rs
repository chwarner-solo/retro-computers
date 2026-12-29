#![no_std]
#![forbid(unsafe_code)]

/// One completed picture, borrowed from whoever drew it.
#[derive(Debug, Clone, Copy)]
pub struct Frame<'a> {
    pub width: usize,
    pub height: usize,
    pub pixels: &'a [u32], // 0x00RRGGBB, row by row
}

/// Port: anything that can show a frame.
pub trait Display {
    fn present(&mut self, frame: Frame<'_>);
}
