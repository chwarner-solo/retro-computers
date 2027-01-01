use atari::Atari130Xe;
use board::Bus;

#[test]
fn pal_register_reports_ntsc() {
    let mut bus = Atari130Xe::new(vec![0; 0x4000], vec![0; 0x2000]);
    assert_eq!(bus.read(0xD014), 0x0F);
}

#[test]
fn mode_2_frame_uses_gtia_colpf2_and_colpf1() {
    let mut os = vec![0; 0x4000];
    os[0x2008] = 0b1010_0101; // char 1, row 0

    let mut bus = Atari130Xe::new(os, vec![0; 0x2000]);

    // Display list at $0600: Mode 2 LMS $0700, JVB $0600
    bus.write(0x0600, 0x42);
    bus.write(0x0601, 0x00);
    bus.write(0x0602, 0x07);
    bus.write(0x0603, 0x41);
    bus.write(0x0604, 0x00);
    bus.write(0x0605, 0x06);
    bus.write(0x0700, 0x01);

    // Classic Atari GR.0 colors: PF2 = blue ($94), PF1 = light blue-white ($9A)
    bus.write(0xD017, 0x9A); // COLPF1
    bus.write(0xD018, 0x94); // COLPF2

    bus.write(0xD409, 0xE0); // CHBASE -> $E000
    bus.write(0xD401, 0x02); // CHACTL
    bus.write(0xD402, 0x00); // DLISTL
    bus.write(0xD403, 0x06); // DLISTH
    bus.write(0xD400, 0x22); // DMACTL

    for _ in 0..114 {
        bus.tick();
    }

    assert_eq!(
        &bus.frame()[..8],
        &[0x9A, 0x94, 0x9A, 0x94, 0x94, 0x9A, 0x94, 0x9A]
    );
}
