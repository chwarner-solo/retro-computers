mod command;

use std::collections::HashSet;
use std::io::{self, Write};

use atari::Atari130Xe;
use board::{Debugger, Event, Machine};
use command::Action;

fn main() -> io::Result<()> {
    let os = std::fs::read("roms/ATARIXL.ROM")?;
    let basic = std::fs::read("roms/ATARIBAS.ROM")?;

    let mut dbg = Debugger::new(Machine::new(Atari130Xe::new(os.clone(), basic.clone())));

    println!(
        "enter = step, r = run, b <hex> = break, t <hex> = trace, screen = draw, reset = reboot, q = quit"
    );
    for line in io::stdin().lines() {
        match command::parse(&line?) {
            Some(Action::Send(cmd)) => match dbg.handle(cmd) {
                Event::Stopped(snap) => println!("{snap} {}", dbg.next_instruction()),
                Event::Running => println!("cycle budget spent"),
                Event::BreakSet(addr) => println!("breakpoint at {addr:04x}"),
            },
            Some(Action::Quit) => break,
            Some(Action::Steps(count)) => {
                for _ in 0..count {
                    let snap = dbg.step();
                    println!("{snap} {}", dbg.next_instruction());
                }
            }
            Some(Action::Dump(addr)) => {
                print!("{addr:04X}:");
                for offset in 0..16 {
                    print!(" {:02X}", dbg.peek(addr.wrapping_add(offset)));
                }
                println!();
            }
            Some(Action::Screen) => {
                let frame = dbg.board().bus().frame();
                let mut any = false;
                for y in 0..240 {
                    let row = &frame[y * 320..(y + 1) * 320];
                    let bg = row[0];
                    if row.iter().any(|&p| p != bg) {
                        any = true;
                        let line: String = row[..80]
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
            Some(Action::Trace(stop)) => {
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
                println!("Write trace.txt ({} addresses)", seen.len());
            }
            Some(Action::Reset) => {
                dbg = Debugger::new(Machine::new(Atari130Xe::new(os.clone(), basic.clone())));
                println!("reset");
            }
            None => println!("?"),
        }
    }
    Ok(())
}
