use super::color::Color;

pub(super) fn total_distance_from_red(instructions: &str) -> usize {
    let mut total_distance = 0;
    let mut current_color = Color::Red;

    for c in instructions.chars() {
        let color = Color::from(c);
        total_distance += color - current_color;
        current_color = color
    }

    total_distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roygbv() {
        assert_eq!(total_distance_from_red("roygbv"), 11);
    }

    #[test]
    fn vbgyor() {
        assert_eq!(total_distance_from_red("vbgyor"), 30);
    }

    #[test]
    fn vvvvvv() {
        assert_eq!(total_distance_from_red("vvvvvv"), 35);
    }

    #[test]
    fn from_puzzle_input() {
        let instructions = include_str!("input").trim();
        assert_eq!(total_distance_from_red(instructions), 3411);
    }
}
