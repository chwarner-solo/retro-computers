use board::{Command, Debugger, Event, FlatRam, Machine};

const LOOP: [u8; 4] = [0xE8, 0x4C, 0x00, 0x80]; // INX; JMP $8000

fn debugger(program: &[u8]) -> Debugger<Machine<FlatRam>> {
    let mut image = vec![0; 0x1_0000];
    image[0x8000..0x8000 + program.len()].copy_from_slice(program);
    image[0xFFFC..0xFFFE].copy_from_slice(&[0x00, 0x80]);
    Debugger::new(Machine::new(FlatRam::new(image)))
}

#[test]
fn step_runs_one_instruction_at_a_time() {
    let mut dbg = debugger(&[0xEA, 0xA9, 0x42]);

    assert_eq!(dbg.step().pc, 0x8000); // out of reset
    assert_eq!(dbg.step().pc, 0x8001);

    let snap = dbg.step();
    assert_eq!((snap.pc, snap.a), (0x8003, 0x42));
}

#[test]
fn step_returns_when_the_cpu_jams() {
    let mut dbg = debugger(&[0x02]);
    dbg.step();

    assert!(dbg.step().jammed);
}

#[test]
fn run_stops_at_a_breakpoint_each_time_around() {
    let mut dbg = debugger(&LOOP);
    dbg.handle(Command::Break(0x8001));

    for expected_x in [1, 2] {
        match dbg.handle(Command::Run { cycles: 100 }) {
            Event::Stopped(snap) => assert_eq!((snap.pc, snap.x), (0x8001, expected_x)),
            other => panic!("expected a stop, got {other:?}"),
        }
    }
}

#[test]
fn run_gives_control_back_when_the_budget_is_spent() {
    let mut dbg = debugger(&LOOP);

    assert!(matches!(
        dbg.handle(Command::Run { cycles: 100 }),
        Event::Running
    ));
}

#[test]
fn shows_the_instruction_about_to_run() {
    let mut dbg = debugger(&[0xEA, 0xA9, 0x42]); // NOP, LDA #$42
    dbg.step(); // out of reset

    assert_eq!(dbg.next_instruction().to_string(), "NOP");
    dbg.step();
    assert_eq!(dbg.next_instruction().to_string(), "LDA #$42");
}

#[test]
fn peek_shows_memory() {
    let dbg = debugger(&[0xEA, 0xA9]);

    assert_eq!(dbg.peek(0x8001), 0xA9);
}
