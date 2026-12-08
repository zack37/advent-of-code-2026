use std::collections::{BTreeMap, HashSet};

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

#[derive(Debug, Eq, PartialEq, Hash)]
enum Instruction<'a> {
    At(IVec2),
    From(IVec2, &'a str),
    Between(&'a str, &'a str),
}

type Instructions<'a> = BTreeMap<&'a str, Vec<Instruction<'a>>>;

pub fn process(input: &str) -> miette::Result<String> {
    let (_, instructions) = parse(input).unwrap();
    let mut seen: HashSet<Instruction> = HashSet::default();
    let result = traverse("X", &instructions, None, &mut seen);

    Ok(format!("{},{}", result.x, result.y))
}

fn traverse(
    id: &str,
    instructions: &Instructions,
    last: Option<(&str, &Instruction)>,
    seen: &mut HashSet<Instruction>,
) -> IVec2 {
    let instruction = match instructions.get(id) {
        Some(ins) => ins,
        None => {
            let last = last.unwrap();
            let id_to_find = instructions
                .iter()
                .find(|(id_p, ins)| ins == &last.1 && id_p != &&id)
                .unwrap()
                .0;
            instructions.get(id_to_find).unwrap()
        }
    };

    let last = Some((id, instruction));

    match instruction.iter().find(|x| !seen.contains(x)).unwrap() {
        Instruction::At(coord) => *coord,
        Instruction::From(coord, id) => traverse(id, instructions, last, seen) + coord,
        Instruction::Between(id_a, id_b) => {
            let a = traverse(id_a, instructions, last, seen);
            let b = traverse(id_b, instructions, last, seen);
            a + ((b - a) / 2)
        }
    }
}

fn parse<'a>(input: &'a str) -> IResult<&'a str, Instructions<'a>> {
    fold_many0(
        terminated(instruction, opt(line_ending)),
        BTreeMap::default,
        |mut acc: Instructions, (id, ins)| {
            acc.entry(id).and_modify(|x| x.push(ins)).or_insert(vec![]);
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
