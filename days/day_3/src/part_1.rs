const TREE: char = '#';

fn parse_input(input: &str) -> Vec<Vec<char>> {
    input
        .trim()
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect()
}

pub fn process(input: &str) -> miette::Result<String> {
    let tokens = parse_input(input);
    let max_size = tokens.len();
    let mut num_squares = 0;

    for row in 0..max_size - 1 {
        for col in 0..max_size - 1 {
            if tokens.get(row).and_then(|x| x.get(col)) == Some(&TREE) {
                for offset in 1..max_size - usize::max(row, col) {
                    let offsets = [
                        tokens.get(row + offset).and_then(|p| p.get(col)),
                        tokens.get(row).and_then(|p| p.get(col + offset)),
                        tokens.get(row + offset).and_then(|p| p.get(col + offset)),
                    ];
                    if offsets.iter().all(|&x| x == Some(&TREE)) {
                        num_squares += 1;
                    }
                }
            }
        }
    }

    Ok(num_squares.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(
        r#"
    #...#
    .....
    .....
    .....
    #...#
        "#,
        "1"
    )]
    #[case(
        r#"
    .#..#
    .....
    .....
    .#..#
    .....
            "#,
        "1"
    )]
    #[case(
        r#"
    .....
    .....
    .##..
    .##..
    .....
            "#,
        "1"
    )]
    #[case(
        r#"
    #.###
    .##.#
    ##.##
    .#.#.
    .##.#
            "#,
        "1"
    )]
    #[case(
        r#"
    #..#
    .##.
    .##.
    #..#
            "#,
        "2"
    )]
    #[case(
        r#"
    #...#
    .....
    ..#.#
    .....
    #.#.#
            "#,
        "2"
    )]
    #[case(
        r#"
    #...#..
    .......
    ..#...#
    .......
    #...#..
    .......
    ..#...#
            "#,
        "2"
    )]
    #[case(
        r#"
    .##..
    .##.#
    .....
    #.##.
    ..##.
            "#,
        "2"
    )]
    #[case(
        r#"
    #.#.#
    .....
    #.#.#
    .....
    #.#.#
            "#,
        "5"
    )]
    #[case(
        r#"
#####
#####
#####
#####
#####
        "#,
        "30"
    )]
    fn handles_sample_input(#[case] input: &str, #[case] expected: &str) -> miette::Result<()> {
        let result = process(input)?;

        assert_eq!(expected, result);

        Ok(())
    }
}
