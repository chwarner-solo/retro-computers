use std::collections::BTreeSet;
use std::io;

use atari::Atari130Xe;
use board::{Board, Machine};
use minifb::{Key, Scale, Window, WindowOptions};

const WIDTH: usize = 320;
const HEIGHT: usize = 240;
const CYCLES_PER_FRAME: u32 = 29_868; // NTSC: 262 lines * 114 cycles

pub fn run(os: Vec<u8>, basic: Vec<u8>) -> io::Result<()> {
    let mut machine = Machine::new(Atari130Xe::new(os, basic));
    let mut pixels = vec![0u32; WIDTH * HEIGHT];
    let mut held: Option<u8> = None;

    let mut window = Window::new(
        "Atari 130XE",
        WIDTH,
        HEIGHT,
        WindowOptions {
            scale: Scale::X2,
            ..WindowOptions::default()
        },
    )
    .map_err(io::Error::other)?;
    window.set_target_fps(60);

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let shift = window.is_key_down(Key::LeftShift) || window.is_key_down(Key::RightShift);
        let next_key = window
            .get_keys()
            .into_iter()
            .find_map(|k| to_atari_key(k, shift));

        match (held, next_key) {
            (prev, Some(code)) if prev != Some(code) => {
                machine.bus_mut().key_down(code);
                held = Some(code);
            }
            (Some(_), None) => {
                machine.bus_mut().key_up();
                held = None;
            }
            _ => {}
        }

        let _ = board::run(&mut machine, CYCLES_PER_FRAME, &BTreeSet::new());

        for (dst, &color) in pixels.iter_mut().zip(machine.bus().frame()) {
            *dst = ntsc_rgb(color);
        }

        window
            .update_with_buffer(&pixels, WIDTH, HEIGHT)
            .map_err(io::Error::other)?;
    }

    Ok(())
}

fn ntsc_rgb(color: u8) -> u32 {
    let hue = (color >> 4) & 0x0F;
    let luma = f32::from((color >> 1) & 0x07) / 7.0;
    let y = if color == 0 {
        0.0
    } else {
        (0.08 + 0.92 * luma).powf(0.72) // gentle CRT lift so $94/$9A pop
    };
    let (i, q) = if hue == 0 {
        (0.0, 0.0)
    } else {
        let angle = (f32::from(hue) - 1.0) * 0.449 - 0.72;
        let sat = 0.26 * (1.0 - 0.45 * y); // taper saturation toward white on bright text
        (sat * angle.cos(), sat * angle.sin())
    };

    let r = (y + 0.956 * i + 0.621 * q).clamp(0.0, 1.0);
    let g = (y - 0.272 * i - 0.647 * q).clamp(0.0, 1.0);
    let b = (y - 1.106 * i + 1.703 * q).clamp(0.0, 1.0);

    (((r * 255.0) as u32) << 16) | (((g * 255.0) as u32) << 8) | ((b * 255.0) as u32)
}

fn to_atari_key(key: Key, shift: bool) -> Option<u8> {
    if shift {
        match key {
            Key::Equal => return Some(0x06), // '+' on Atari
            Key::Key8 => return Some(0x07),  // '*' on Atari
            _ => {}
        }
    }

    let base = match key {
        Key::A => 0x3F,
        Key::B => 0x15,
        Key::C => 0x12,
        Key::D => 0x3A,
        Key::E => 0x2A,
        Key::F => 0x38,
        Key::G => 0x3D,
        Key::H => 0x39,
        Key::I => 0x0D,
        Key::J => 0x01,
        Key::K => 0x05,
        Key::L => 0x00,
        Key::M => 0x25,
        Key::N => 0x23,
        Key::O => 0x08,
        Key::P => 0x0A,
        Key::Q => 0x2F,
        Key::R => 0x28,
        Key::S => 0x3E,
        Key::T => 0x2D,
        Key::U => 0x0B,
        Key::V => 0x10,
        Key::W => 0x2E,
        Key::X => 0x16,
        Key::Y => 0x2B,
        Key::Z => 0x17,
        Key::Key0 => 0x32,
        Key::Key1 => 0x1F,
        Key::Key2 => 0x1E,
        Key::Key3 => 0x1A,
        Key::Key4 => 0x18,
        Key::Key5 => 0x1D,
        Key::Key6 => 0x1B,
        Key::Key7 => 0x33,
        Key::Key8 => 0x35,
        Key::Key9 => 0x30,
        Key::Space => 0x21,
        Key::Enter => 0x0C,
        Key::Backspace => 0x34,
        Key::Comma => 0x20,
        Key::Period => 0x22,
        Key::Slash => 0x26,
        Key::Semicolon => 0x02,
        Key::Equal => 0x0F,
        Key::Minus => 0x0E,
        Key::Apostrophe => 0x1E, // shifted '"' on Atari is Shift+2
        _ => return None,
    };
    Some(if shift { base | 0x40 } else { base })
}
