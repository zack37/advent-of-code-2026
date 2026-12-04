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

    for y in 0..max_size - 1 {
        for x in 0..max_size - 1 {
            if tokens.get(y).and_then(|row| row.get(x)) == Some(&TREE) {
                for size in 1..max_size + 1 {
                    for rotation in 0..size {
                        let (top_x, top_y) = ((x + size).wrapping_sub(rotation), y + rotation);
                        let (side_x, side_y) = ((x + size).wrapping_sub(2 * rotation), y + size);
                        let (bottom_x, bottom_y) =
                            (x.wrapping_sub(rotation), (y + size).wrapping_sub(rotation));
                        let offsets = [
                            tokens.get(top_y).and_then(|p| p.get(top_x)),
                            tokens.get(side_y).and_then(|p| p.get(side_x)),
                            tokens.get(bottom_y).and_then(|p| p.get(bottom_x)),
                        ];
                        if (x, y) != (side_x, side_y) && offsets.iter().all(|&x| x == Some(&TREE)) {
                            num_squares += 1;
                        }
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
            .#...
            ....#
            .....
            #....
            ...#.
            "#,
        "1"
    )]
    #[case(
        r#"
            ..#..
            .....
            #...#
            .....
            ..#..
            "#,
        "1"
    )]
    #[case(
        r#"
        ....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....
        "#,
        "1"
    )]
    #[case::rotationless_six(
        r#"
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#
        "#,
        "6"
    )]
    #[case::rotation_six(
        r#"
        ..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..
        "#,
        "6"
    )]
    #[case::five(
        r#"
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
        "#,
        "5"
    )]
    #[case::one_ninety_six(
        r#"
        #######
        #######
        #######
        #######
        #######
        #######
        #######
        "#,
        "196"
    )]
    fn handles_sample_input(#[case] input: &str, #[case] expected: &str) -> miette::Result<()> {
        let result = process(input)?;

        assert_eq!(expected, result);

        Ok(())
    }
}
