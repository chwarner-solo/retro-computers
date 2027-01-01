use atari::Atari130Xe;
use board::Bus;

fn run(bus: &mut Atari130Xe, lines: u32) {
    for _ in 0..lines * 114 {
        bus.tick();
    }
}

#[test]
fn vcount_is_the_scan_line_halved_and_wraps_each_frame() {
    let mut bus = Atari130Xe::new(vec![0; 0x4000], vec![0; 0x2000]);
    assert_eq!(bus.read(0xD40B), 0);

    run(&mut bus, 2);
    assert_eq!(bus.read(0xD40B), 1);

    run(&mut bus, 242); // line 244
    assert_eq!(bus.read(0xD40B), 0x7A);

    run(&mut bus, 18); // line 262, back to the top
    assert_eq!(bus.read(0xD40B), 0);
}
#[test]
fn vbi_fires_at_line_248_when_enabled_in_nmien() {
    let mut bus = Atari130Xe::new(vec![0; 0x4000], vec![0; 0x2000]);
    bus.write(0xD40E, 0x40); // NMIEN: enable VBI (bit 6)

    run(&mut bus, 247);
    assert!(!bus.lines().nmi);
    assert_eq!(bus.read(0xD40F) & 0x40, 0);

    run(&mut bus, 1); // line 248 (start of VBLANK)
    assert!(bus.lines().nmi);
    assert_ne!(bus.read(0xD40F) & 0x40, 0);
}

#[test]
fn vbi_stays_low_when_disabled_in_nmien() {
    let mut bus = Atari130Xe::new(vec![0; 0x4000], vec![0; 0x2000]);

    run(&mut bus, 248);
    assert!(!bus.lines().nmi);
    assert_eq!(bus.read(0xD40F) & 0x40, 0);
}

#[test]
fn writing_nmires_clears_nmist_and_drops_nmi_line() {
    let mut bus = Atari130Xe::new(vec![0; 0x4000], vec![0; 0x2000]);
    bus.write(0xD40E, 0x40);
    run(&mut bus, 248);
    assert!(bus.lines().nmi);

    bus.write(0xD40F, 0x00); // NMIRES

    assert!(!bus.lines().nmi);
    assert_eq!(bus.read(0xD40F), 0x00);
}

#[test]
fn dli_fires_from_display_list_when_dmactl_and_nmien_enable_it() {
    let mut bus = Atari130Xe::new(vec![0; 0x4000], vec![0; 0x2000]);

    // Display list at $0600:
    //   $F0 = 8 blank lines + DLI (bit 7)
    //   $41 $00 $06 = JVB back to $0600
    bus.write(0x0600, 0xF0);
    bus.write(0x0601, 0x41);
    bus.write(0x0602, 0x00);
    bus.write(0x0603, 0x06);

    bus.write(0xD402, 0x00); // DLISTL
    bus.write(0xD403, 0x06); // DLISTH
    bus.write(0xD400, 0x20); // DMACTL: enable display list DMA
    bus.write(0xD40E, 0x80); // NMIEN: enable DLI (bit 7)

    // First DLI fires on the last scanline of the 8-line blank instruction
    run(&mut bus, 8);
    assert!(bus.lines().nmi);
    assert_ne!(bus.read(0xD40F) & 0x80, 0);
}

#[test]
fn dli_does_not_fire_when_display_list_dma_is_disabled() {
    let mut bus = Atari130Xe::new(vec![0; 0x4000], vec![0; 0x2000]);
    bus.write(0x0600, 0xF0);
    bus.write(0x0601, 0x41);
    bus.write(0x0602, 0x00);
    bus.write(0x0603, 0x06);

    bus.write(0xD402, 0x00);
    bus.write(0xD403, 0x06);
    bus.write(0xD400, 0x00); // DMACTL: DL DMA off
    bus.write(0xD40E, 0x80); // NMIEN: enable DLI

    run(&mut bus, 16);
    assert!(!bus.lines().nmi);
    assert_eq!(bus.read(0xD40F) & 0x80, 0);
}

#[test]
fn mode_2_renders_glyph_and_inverse_character_from_chbase() {
    let mut os = vec![0; 0x4000];
    // OS ROM maps $C000..=$FFFF, so $E000 is offset $2000.
    os[0x2000] = 0b0000_0000; // char 0, row 0 (blank; inverted by $80)
    os[0x2008] = 0b1010_0101; // char 1, row 0

    let mut bus = Atari130Xe::new(os, vec![0; 0x2000]);

    // Display list at $0600: Mode 2 LMS $0700, JVB $0600
    bus.write(0x0600, 0x42);
    bus.write(0x0601, 0x00);
    bus.write(0x0602, 0x07);
    bus.write(0x0603, 0x41);
    bus.write(0x0604, 0x00);
    bus.write(0x0605, 0x06);

    // Screen RAM at $0700: char 1, then inverse char 0
    bus.write(0x0700, 0x01);
    bus.write(0x0701, 0x80);

    bus.write(0xD409, 0xE0); // CHBASE -> $E000
    bus.write(0xD401, 0x02); // CHACTL -> normal inverse
    bus.write(0xD402, 0x00); // DLISTL
    bus.write(0xD403, 0x06); // DLISTH
    bus.write(0xD400, 0x22); // DMACTL -> normal width + DL DMA

    bus.write(0xD017, 0x0E); // COLPF (forground)
    bus.write(0xD018, 0x00); // COLPF (background)

    run(&mut bus, 1);

    let line0 = &bus.frame()[..16];
    assert_eq!(
        line0,
        &[
            0x0E, 0, 0x0E, 0, 0, 0x0E, 0, 0x0E, 0x0E, 0x0E, 0x0E, 0x0E, 0x0E, 0x0E, 0x0E, 0x0E
        ]
    );
}
