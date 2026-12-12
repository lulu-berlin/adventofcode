use super::{Color, required_instructions};

fn total_number_of_required_instructions(list: &str) -> usize {
    list.lines()
        .map(|line| {
            required_instructions(
                line.chars()
                    .map(Color::from_char)
                    .collect::<Vec<Color>>()
                    .as_slice(),
            )
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list() {
        assert_eq!(
            total_number_of_required_instructions(
                "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"
            ),
            16
        );
    }

    #[test]
    fn from_puzzle_input() {
        let barcodes = include_str!("input");
        assert_eq!(total_number_of_required_instructions(barcodes), 8057);
    }
}
