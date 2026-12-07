use crate::aoc_2026::day2::part1::total_distance_from_red;

use super::color::Color;

fn rearrange_to_maximize_distance(instructions: &str) -> (String, usize) {
    let mut map = instructions.chars().fold([0usize; 6], |mut map, c| {
        map[Color::from(c).to_int()] += 1;
        map
    });

    let mut current_color = Color::Red;

    let rearranged_instructions: String = (0..instructions.len())
        .map(move |_| {
            let next_color_index = find_longest_distance(&map, current_color);
            map[next_color_index] -= 1;
            current_color = Color::from(next_color_index);
            current_color.to_char()
        })
        .collect();

    let distance_from_red = total_distance_from_red(&rearranged_instructions[..]);

    (rearranged_instructions, distance_from_red)
}

fn find_longest_distance(map: &[usize; 6], current_color: Color) -> usize {
    for color in current_color.iter_backwards() {
        let color_index = color.to_int();

        if map[color_index] > 0 {
            return color_index;
        }
    }

    panic!("The color map is empty.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vrvbvg() {
        assert_eq!(
            rearrange_to_maximize_distance("vrvbvg"),
            (String::from("rvvvbg"), 33)
        );
    }

    #[test]
    fn groovyyoyo() {
        assert_eq!(
            rearrange_to_maximize_distance("groovyyoyo"),
            (String::from("rvgyyyoooo"), 55)
        );
    }

    #[test]
    fn roygbvroygbvroygbv() {
        assert_eq!(
            rearrange_to_maximize_distance("roygbvroygbvroygbv"),
            (String::from("rrrvvvbbbgggyyyooo"), 103)
        );
    }

    #[test]
    fn from_puzzle_input() {
        let instructions = include_str!("input").trim();

        assert_eq!(
            rearrange_to_maximize_distance(instructions),
            (
                String::from(
                    "rrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrr\
                    rrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrr\
                    rrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrr\
                    rrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrr\
                    rrrrrrrrrrrvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvv\
                    vvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvv\
                    vvvvvvvvgggggggggggggggggggggggggggggggggggggggggggggggggg\
                    gggggggggggggggggggggggggggggggggggggggggggggggggggggggggg\
                    gggggggggggggggggggggggggggggggggggggggggggggggggggggggggg\
                    gggggggggggggggggggggggggggggggggggggggggggggggggggggggggg\
                    gggggggggggggggggggggggggggyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy\
                    yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy\
                    yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyoooooooooooooooooo\
                    oooooooooooooooooooooooooooooooooooooooooooooooooooooooooo\
                    oooooooooooooooooooooooooooooooooooooooooooooooooooooooooo\
                    oooooooooooooooooooooooooooooooooooooooooooooooooooooooooo\
                    ooooooooooo"
                ),
                5623
            )
        );
    }
}
