mod command;

use std::collections::HashSet;
use std::io::{self, Write};

use atari::Atari130Xe;
use board::{Command, Debugger, Event, Machine};
use command::Action;

const HELP: &str = "enter = step, r = run, b <hex> = break, t <hex> = trace, screen = draw, reset = reboot, q = quit";
const SCREEN_WIDTH: usize = 320;
const SCREEN_HEIGHT: usize = 240;

type AtariDebugger = Debugger<Machine<Atari130Xe>>;

pub fn run(os: Vec<u8>, basic: Vec<u8>) -> io::Result<()> {
    let mut dbg = make_debugger(&os, &basic);

    println!("{HELP}");
    for line in io::stdin().lines() {
        match command::parse(&line?) {
            Some(Action::Send(cmd)) => handle_command(&mut dbg, cmd),
            Some(Action::Steps(count)) => step_many(&mut dbg, count),
            Some(Action::Dump(addr)) => dump(&mut dbg, addr),
            Some(Action::Screen) => draw_screen(dbg.board().bus().frame()),
            Some(Action::Trace(stop)) => trace(&mut dbg, stop)?,
            Some(Action::Reset) => {
                make_debugger(&os, &basic);
                println!("reset");
            }
            Some(Action::Quit) => break,
            None => println!("?"),
        }
    }
    Ok(())
}

fn make_debugger(os: &[u8], basic: &[u8]) -> AtariDebugger {
    Debugger::new(Machine::new(Atari130Xe::new(os.to_vec(), basic.to_vec())))
}

fn handle_command(dbg: &mut AtariDebugger, cmd: Command) {
    match dbg.handle(cmd) {
        Event::Stopped(snap) => println!("{snap} {}", dbg.next_instruction()),
        Event::Running => println!("cycle budget spent"),
        Event::BreakSet(addr) => println!("breakpoint at {addr:04x}"),
    }
}

fn step_many(dbg: &mut AtariDebugger, count: u32) {
    for _ in 0..count {
        let snap = dbg.step();
        println!("{snap} {}", dbg.next_instruction());
    }
}

fn dump(dbg: &mut AtariDebugger, addr: u16) {
    print!("{addr:04x}:");
    for offset in 0..16 {
        print!("{:02X}", dbg.peek(addr.wrapping_add(offset)));
    }
    println!();
}

fn draw_screen(frame: &[u8]) {
    let mut any = false;
    for y in 0..SCREEN_HEIGHT {
        let row = &frame[y * SCREEN_WIDTH..(y + 1) * SCREEN_WIDTH];
        let bg = row[0];
        if row.iter().any(|&p| p != bg) {
            any = true;
            let line: String = row[0..80]
                .iter()
                .map(|&p| if p != bg { '█' } else { ' ' })
                .collect();
            println!("{line}");
        }
    }
    if !any {
        println!("(blank screen)");
    }
}

fn trace(dbg: &mut AtariDebugger, stop: u16) -> io::Result<()> {
    let mut out = std::fs::File::create("trace.txt")?;
    let mut seen = HashSet::new();
    for _ in 0..5_000_000 {
        let snap = dbg.step();
        if seen.insert(snap.pc) {
            writeln!(out, "{snap} {}", dbg.next_instruction())?;
        }
        if snap.pc == stop || snap.jammed {
            break;
        }
    }
    println!("Write trace.txt ({} address)", seen.len());
    Ok(())
}
