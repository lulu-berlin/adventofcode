use super::{Forest, Position};

impl Forest {
    fn squares(&self) -> usize {
        let mut squares = 0;

        for y in 0..self.height() {
            let mut trees = Vec::with_capacity(self.width());

            for x in (0..self.width()).rev() {
                if self.get(x, y) == Position::Tree {
                    trees.push(x);
                }
            }

            while let Some(x1) = trees.pop() {
                for &x2 in trees.as_slice() {
                    let side_length = x2 - x1;

                    if self.is_square_from_top_left_corner(x1, y, side_length) {
                        squares += 1;
                    }
                }
            }
        }

        squares
    }

    fn is_square_from_top_left_corner(&self, x1: usize, y1: usize, side_length: usize) -> bool {
        let x2 = x1 + side_length;
        let y2 = y1 + side_length;

        self.get(x1, y1) == Position::Tree
            && self.get(x2, y1) == Position::Tree
            && self.get(x1, y2) == Position::Tree
            && self.get(x2, y2) == Position::Tree
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_str_empty() {
        let forest = Forest::from("...\n...\n...\n");

        assert_eq!(forest.get(0, 0), Position::Ground);
        assert_eq!(forest.get(1, 0), Position::Ground);
        assert_eq!(forest.get(2, 0), Position::Ground);
        assert_eq!(forest.get(0, 1), Position::Ground);
        assert_eq!(forest.get(1, 1), Position::Ground);
        assert_eq!(forest.get(2, 1), Position::Ground);
        assert_eq!(forest.get(0, 2), Position::Ground);
        assert_eq!(forest.get(1, 2), Position::Ground);
        assert_eq!(forest.get(2, 2), Position::Ground);
    }

    #[test]
    fn from_str_one_tree() {
        let forest = Forest::from("...\n#..\n...\n");

        assert_eq!(forest.get(0, 0), Position::Ground);
        assert_eq!(forest.get(1, 0), Position::Ground);
        assert_eq!(forest.get(2, 0), Position::Ground);
        assert_eq!(forest.get(0, 1), Position::Tree);
        assert_eq!(forest.get(1, 1), Position::Ground);
        assert_eq!(forest.get(2, 1), Position::Ground);
        assert_eq!(forest.get(0, 2), Position::Ground);
        assert_eq!(forest.get(1, 2), Position::Ground);
        assert_eq!(forest.get(2, 2), Position::Ground);
    }

    #[test]
    fn squares_0() {
        assert_eq!(
            Forest::from(
                "...
...
...",
            )
            .squares(),
            0
        );

        assert_eq!(
            Forest::from(
                "#..
...
...",
            )
            .squares(),
            0
        );
    }

    #[test]
    fn squares_1() {
        assert_eq!(
            Forest::from(
                "#...#
.....
.....
.....
#...#"
            )
            .squares(),
            1
        );

        assert_eq!(
            Forest::from(
                ".#..#
.....
.....
.#..#
....."
            )
            .squares(),
            1
        );

        assert_eq!(
            Forest::from(
                ".....
.....
.##..
.##..
....."
            )
            .squares(),
            1
        );

        assert_eq!(
            Forest::from(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            )
            .squares(),
            1
        );
    }

    #[test]
    fn squares_2() {
        assert_eq!(
            Forest::from(
                "#..#
.##.
.##.
#..#"
            )
            .squares(),
            2
        );

        assert_eq!(
            Forest::from(
                "#...#
.....
..#.#
.....
#.#.#"
            )
            .squares(),
            2
        );

        assert_eq!(
            Forest::from(
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
            )
            .squares(),
            2
        );

        assert_eq!(
            Forest::from(
                ".##..
.##.#
.....
#.##.
..##."
            )
            .squares(),
            2
        );
    }

    #[test]
    fn squares_5() {
        assert_eq!(
            Forest::from(
                "#.#.#
.....
#.#.#
.....
#.#.#"
            )
            .squares(),
            5
        );
    }

    #[test]
    fn squares_30() {
        assert_eq!(
            Forest::from(
                "#####
#####
#####
#####
#####"
            )
            .squares(),
            30
        );
    }

    #[test]
    fn from_puzzle_input() {
        let forest = include_str!("input");
        assert_eq!(Forest::from(forest).squares(), 394);
    }
}
