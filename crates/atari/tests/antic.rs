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
