use itertools::{Itertools, repeat_n};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, space0},
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy)]
enum Command {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Oct,
    Backspace,
}

fn process_command(command: &Command, acc: i32) -> i32 {
    match command {
        Command::Append(x) => acc * 10 + x,
        Command::Multiply(x) => acc * x,
        Command::Divide(x) => acc / x,
        Command::Replace(from, to) => acc
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse::<i32>()
            .unwrap(),
        Command::Oct => format!("{:o}", acc).parse::<i32>().unwrap(),
        Command::Backspace => acc / 10,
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

    let mut result = BTreeSet::new();
    for cmds in commands
        .iter()
        .permutations(1)
        .chain(repeat_n(commands.iter(), 2).multi_cartesian_product())
        .chain(repeat_n(commands.iter(), 3).multi_cartesian_product())
    {
        let mut acc = 0;
        for cmd in &cmds {
            acc = process_command(*cmd, acc);
        }
        result.insert(acc);
    }

    Ok(result.iter().sum::<i32>().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use miette::{Context, IntoDiagnostic};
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

        assert_eq!("4268", result);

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
        // let (_, commands) = parse_commands(input).unwrap();
        let input = input.to_string();
        eprintln!("Test input: {input}");
        let (_, commands) = parse_commands(&input)
            .map_err(|e| e.to_owned())
            .into_diagnostic()
            .wrap_err("Failed to parse input")?;
        let mut result = 0;
        for command in commands {
            result = process_command(&command, result);
        }

        assert_eq!(expected, result.to_string());

        Ok(())
    }
}
