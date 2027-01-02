use board::Command;

pub enum Action {
    Send(Command),
    Steps(u32),
    Dump(u16),
    Trace(u16),
    Screen,
    Reset,
    Quit,
}

pub fn parse(line: &str) -> Option<Action> {
    let mut words = line.split_whitespace();

    let command = match words.next().unwrap_or("s") {
        "s" => Command::Step,
        "r" => Command::Run { cycles: 1_000_000 },
        "b" => Command::Break(u16::from_str_radix(words.next()?, 16).ok()?),
        "q" => return Some(Action::Quit),
        "n" => return Some(Action::Steps(words.next()?.parse().ok()?)),
        "m" => return Some(Action::Dump(u16::from_str_radix(words.next()?, 16).ok()?)),
        "t" => return Some(Action::Trace(u16::from_str_radix(words.next()?, 16).ok()?)),
        "reset" => return Some(Action::Reset),
        "screen" => return Some(Action::Screen),
        _ => return None,
    };

    Some(Action::Send(command))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_what_the_user_types() {
        assert!(matches!(parse(""), Some(Action::Send(Command::Step))));
        assert!(matches!(
            parse("r"),
            Some(Action::Send(Command::Run { .. }))
        ));
        assert!(matches!(
            parse("b 8001"),
            Some(Action::Send(Command::Break(0x8001)))
        ));
        assert!(matches!(parse("q"), Some(Action::Quit)));
        assert!(parse("b zz").is_none());

        assert!(matches!(parse("n 20"), Some(Action::Steps(20))));
        assert!(matches!(parse("m a000"), Some(Action::Dump(0xA000))));
        assert!(parse("m").is_none());

        assert!(matches!(parse("t c420"), Some(Action::Trace(0xC420))));
        assert!(parse("t").is_none());
        assert!(matches!(parse("reset"), Some(Action::Reset)));
        assert!(matches!(parse("screen"), Some(Action::Screen)));
    }
}
