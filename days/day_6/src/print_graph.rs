use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::Write;

use miette::IntoDiagnostic;
use nom::bytes::complete::tag;
use nom::character::complete::{digit1, line_ending};
use nom::combinator::opt;
use nom::multi::{fold_many0, separated_list1};
use nom::sequence::{separated_pair, terminated};
use nom::{IResult, Parser};

pub fn process(input: &str) -> miette::Result<String> {
    let (_, nodes) = nodes(input).unwrap();
    let mut file = File::create("graph.dot").into_diagnostic()?;
    writeln!(
        file,
        r#"graph Grid {{
        1 [style=filled,fillcolor=red]
        2 [style=filled,fillcolor=green]
        3 [style=filled,fillcolor=blue]
        2026 [style=filled,fillcolor=magenta]"#
    )
    .into_diagnostic()?;
    for (id, conns) in &nodes {
        for conn in conns.iter() {
            writeln!(file, "  {id} -- {conn}").into_diagnostic()?;
        }
    }
    writeln!(file, "}}").into_diagnostic()?;

    let edge_count = nodes.iter().filter(|(_id, conns)| conns.len() == 3).count();

    println!("edge_count {}", (edge_count + 8) / 4);

    Ok("Not the answer".to_string())
}

fn nodes(input: &str) -> IResult<&str, BTreeMap<&str, BTreeSet<&str>>> {
    fold_many0(
        terminated(node, opt(line_ending)),
        BTreeMap::default,
        |mut acc: BTreeMap<&str, BTreeSet<&str>>, (id, connections)| {
            for conn in connections {
                acc.entry(id)
                    .and_modify(|set| {
                        set.insert(conn);
                    })
                    .or_insert(BTreeSet::from([conn]));
                acc.entry(conn)
                    .and_modify(|set| {
                        set.insert(id);
                    })
                    .or_insert(BTreeSet::from([id]));
            }
            acc
        },
    )
    .parse(input)
}

fn node(input: &str) -> IResult<&str, (&str, Vec<&str>)> {
    separated_pair(digit1, tag("-"), separated_list1(tag(","), digit1)).parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_sample_input() -> miette::Result<()> {
        let input = include_str!("./inputs/sample.txt");
        let result = process(input)?;

        assert_eq!("6", result);

        Ok(())
    }
}
