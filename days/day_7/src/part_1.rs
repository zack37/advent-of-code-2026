use std::collections::BTreeMap;

use glam::IVec2;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::tag,
    character::complete::{self, alpha1, line_ending},
    combinator::opt,
    multi::fold_many0,
    sequence::{preceded, separated_pair, terminated},
};

#[derive(Debug)]
enum Instruction<'a> {
    At(IVec2),
    From(IVec2, &'a str),
    Between(&'a str, &'a str),
}

pub fn process(input: &str) -> miette::Result<String> {
    let (_, instructions) = parse(input).unwrap();
    let result = traverse("SHOVEL", &instructions);

    Ok(format!("{},{}", result.x, result.y))
}

fn traverse(id: &str, instructions: &BTreeMap<&str, Instruction>) -> IVec2 {
    let instruction = instructions.get(id).expect("Input should be valid");
    match instruction {
        Instruction::At(coord) => *coord,
        Instruction::From(coord, id) => traverse(id, instructions) + coord,
        Instruction::Between(id_a, id_b) => {
            let a = traverse(id_a, instructions);
            let b = traverse(id_b, instructions);
            a + ((b - a) / 2)
        }
    }
}

fn parse<'a>(input: &'a str) -> IResult<&'a str, BTreeMap<&'a str, Instruction<'a>>> {
    fold_many0(
        terminated(instruction, opt(line_ending)),
        BTreeMap::default,
        |mut acc: BTreeMap<&str, Instruction>, (id, op)| {
            acc.insert(id, op);
            acc
        },
    )
    .parse(input)
}

fn instruction<'a>(input: &'a str) -> IResult<&'a str, (&'a str, Instruction<'a>)> {
    let (input, id) = terminated(alpha1, tag(" is ")).parse(input)?;
    let (input, op) = alt((
        preceded(tag("at "), ivec2).map(Instruction::At),
        preceded(
            tag("between "),
            separated_pair(alpha1, tag(" and "), alpha1),
        )
        .map(|(a, b)| Instruction::Between(a, b)),
        separated_pair(ivec2, tag(" from "), alpha1).map(|(pos, id)| Instruction::From(pos, id)),
    ))
    .parse(input)?;

    Ok((input, (id, op)))
}

fn ivec2(input: &str) -> IResult<&str, IVec2> {
    separated_pair(complete::i32, tag(","), complete::i32)
        .map(|(a, b)| IVec2::new(a, b))
        .parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_sample_input() -> miette::Result<()> {
        let input = include_str!("./inputs/sample.txt");
        let result = process(input)?;

        assert_eq!("10185,13797", result);

        Ok(())
    }
}
