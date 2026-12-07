use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, space0},
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};
use std::collections::{BTreeSet, VecDeque};

#[derive(Debug, Clone, Copy)]
enum Command {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Oct,
    Backspace,
}

#[derive(Debug, Default, Clone, Copy)]
struct Engine {
    value: i32,
}

impl Engine {
    pub fn apply(&mut self, command: &Command) {
        let next = match command {
            Command::Append(x) => self.value * 10 + x,
            Command::Multiply(x) => self.value * x,
            Command::Divide(x) => self.value / x,
            Command::Replace(from, to) => self
                .value
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse::<i32>()
                .unwrap(),
            Command::Oct => format!("{:o}", self.value).parse::<i32>().unwrap(),
            Command::Backspace => self.value / 10,
        };
        if next < 10000 {
            self.value = next;
        }
    }
}

fn parse_commands(input: &str) -> IResult<&str, Vec<Command>> {
    separated_list1(space0, operation).parse(input)
}

fn operation(input: &str) -> IResult<&str, Command> {
    delimited(
        tag("["),
        alt((
            separated_pair(complete::i32, tag("->"), complete::i32)
                .map(|(from, to)| Command::Replace(from, to)),
            complete::i32.map(Command::Append),
            preceded(tag("*"), complete::i32).map(Command::Multiply),
            preceded(tag("/"), complete::i32).map(Command::Divide),
            tag("oct").map(|_| Command::Oct),
            tag("bksp").map(|_| Command::Backspace),
        )),
        tag("]"),
    )
    .parse(input)
}

pub fn process(input: &str) -> miette::Result<String> {
    let (_, commands) = parse_commands(input).unwrap();

    let mut results = BTreeSet::new();
    let mut next = VecDeque::from([Engine::default()]);
    while let Some(engine) = next.pop_front() {
        for cmd in commands.iter() {
            let mut engine = engine.clone();
            engine.apply(&cmd);
            if !results.contains(&engine.value) {
                results.insert(engine.value);
                next.push_back(engine);
            }
        }
    }

    Ok(results.iter().sum::<i32>().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn handles_sample_input() -> miette::Result<()> {
        tracing_subscriber::fmt::fmt()
            .with_line_number(true)
            .without_time()
            .with_level(false)
            .init();
        let input = include_str!("./inputs/sample.txt");
        let result = process(input)?;

        assert_eq!("35332647", result);

        Ok(())
    }

    #[rstest]
    #[case("[9] [oct] [bksp]", "1")]
    #[case("[9] [/2] [/2]", "2")]
    #[case("[9] [/2]", "4")]
    #[case("[9] [oct] [/2]", "5")]
    #[case("[9] [*9] [bksp]", "8")]
    #[case("[9]", "9")]
    #[case("[9] [oct]", "11")]
    #[case("[9] [oct] [oct]", "13")]
    #[case("[9] [/2] [*9]", "36")]
    #[case("[9] [*9] [/2]", "40")]
    #[case("[9] [9] [/2]", "49")]
    #[case("[9] [*9]", "81")]
    #[case("[9] [*9] [1->9]", "89")]
    #[case("[9] [9]", "99")]
    #[case("[9] [oct] [9]", "119")]
    #[case("[9] [*9] [oct]", "121")]
    #[case("[9] [9] [oct]", "143")]
    #[case("[9] [*9] [*9]", "729")]
    #[case("[9] [*9] [9]", "819")]
    #[case("[9] [9] [*9]", "891")]
    #[case("[9] [9] [9]", "999")]
    fn one_example(#[case] input: &str, #[case] expected: &str) -> miette::Result<()> {
        let (_, commands) = parse_commands(input).unwrap();
        let mut engine = Engine::default();
        for command in commands {
            engine.apply(&command);
        }

        assert_eq!(expected, engine.value.to_string());

        Ok(())
    }
}
