use std::collections::{BTreeMap, BTreeSet, VecDeque};

use nom::bytes::complete::tag;
use nom::character::complete::{digit1, line_ending};
use nom::combinator::opt;
use nom::multi::{fold_many0, separated_list1};
use nom::sequence::{separated_pair, terminated};
use nom::{IResult, Parser};

pub fn process(input: &str) -> miette::Result<String> {
    let (_, nodes) = nodes(input).unwrap();
    let edge_count = nodes.iter().filter(|(_, conns)| conns.len() == 3).count();
    let edge_length = edge_count / 4 + 2;
    println!("edge_count: {edge_count}");

    let corners = nodes
        .iter()
        .filter_map(|(id, conns)| if conns.len() == 2 { Some(id) } else { None })
        .collect::<Vec<_>>();

    let center = corners
        .iter()
        .map(|corner| {
            let mut map = BTreeMap::<&str, usize>::default();
            let mut next = VecDeque::from([(**corner, 0)]);
            while let Some((next_id, distance)) = next.pop_front() {
                let next_distance = distance + 1;
                if next_distance >= edge_length {
                    continue;
                }
                let conns = nodes.get(next_id).unwrap();
                for conn in conns {
                    if map.get(conn).is_none() {
                        map.insert(conn, distance + 1);
                        next.push_back((conn, distance + 1));
                    }
                }
            }
            map.iter()
                .filter(|v| v.1 == &(edge_length - 1) && !corners.contains(&v.0))
                .map(|(id, _)| *id)
                .collect::<BTreeSet<_>>()
        })
        .reduce(|possible_centers, next_centers| {
            possible_centers
                .intersection(&next_centers)
                .copied()
                .collect()
        })
        .unwrap();

    assert!(center.len() == 1);
    Ok(center.iter().next().unwrap().to_string())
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
