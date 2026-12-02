fn get_next(color: char) -> char {
    match color {
        'r' => 'o',
        'o' => 'y',
        'y' => 'g',
        'g' => 'b',
        'b' => 'v',
        'v' => 'r',
        _ => panic!("Not a valid color"),
    }
}

pub fn process(input: &str) -> miette::Result<String> {
    let mut current_pos = 'r';
    let mut total = 0;
    for waypoint in input.trim().chars() {
        current_pos = get_next(current_pos);
        total += 1;
        while current_pos != waypoint {
            current_pos = get_next(current_pos);
            total += 1;
        }
    }

    Ok(total.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_sample_input() -> miette::Result<()> {
        let input = "obbvb";
        let result = process(input)?;

        assert_eq!("16", result);

        Ok(())
    }

    #[test]
    fn example_2() -> miette::Result<()> {
        let input = "roygbv";
        let result = process(input)?;

        assert_eq!("11", result);

        Ok(())
    }

    #[test]
    fn example_3() -> miette::Result<()> {
        let input = "vbgyor";
        let result = process(input)?;

        assert_eq!("30", result);
        Ok(())
    }

    #[test]
    fn example_4() -> miette::Result<()> {
        let input = "vvvvvv";
        let result = process(input)?;

        assert_eq!("35", result);
        Ok(())
    }
}
