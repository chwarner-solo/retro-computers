use board::Command;

pub enum Action {
    Send(Command),
    Quit,
}

pub fn parse(line: &str) -> Option<Action> {
    let mut words = line.split_whitespace();

    let command = match words.next().unwrap_or("s") {
        "s" => Command::Step,
        "r" => Command::Run { cycles: 1_000_000 },
        "b" => Command::Break(u16::from_str_radix(words.next()?, 16).ok()?),
        "q" => return Some(Action::Quit),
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
    }
}
