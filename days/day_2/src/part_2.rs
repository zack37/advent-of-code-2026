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

fn get_distance_preference(color: char) -> u8 {
    // Colors sorted by their distance from red
    match color {
        'r' => 0,
        'o' => 5,
        'y' => 4,
        'g' => 3,
        'b' => 2,
        'v' => 1,
        _ => panic!("Not a valid color"),
    }
}

pub fn process(input: &str) -> miette::Result<String> {
    let mut current_pos = 'r';
    let mut total = 0;
    let mut input: Vec<char> = input.trim().chars().collect();
    input.sort_by(|a, b| get_distance_preference(*a).cmp(&get_distance_preference(*b)));
    for waypoint in input.into_iter() {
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
        let input = "rybryb";
        let result = process(input)?;

        assert_eq!("32", result);

        Ok(())
    }

    #[test]
    fn example_2() -> miette::Result<()> {
        let input = "vrvbvg";
        let result = process(input)?;

        assert_eq!("33", result);

        Ok(())
    }

    #[test]
    fn example_3() -> miette::Result<()> {
        let input = "groovyyoyo";
        let result = process(input)?;

        assert_eq!("55", result);

        Ok(())
    }

    #[test]
    fn example_4() -> miette::Result<()> {
        let input = "roygbvroygbvroygbv";
        let result = process(input)?;

        assert_eq!("103", result);

        Ok(())
    }
}
