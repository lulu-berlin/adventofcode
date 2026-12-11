use super::{Forest, Position};

impl Forest {
    fn all_squares(&self) -> usize {
        let mut squares = 0;

        let mut trees = Vec::with_capacity(self.grid.len());

        for x in (0..self.width()).rev() {
            for y in (0..self.height()).rev() {
                if self.get(x, y) == Position::Tree {
                    trees.push((x, y));
                }
            }
        }

        while let Some((x1, y1)) = trees.pop() {
            for (x2, y2) in trees.iter().copied() {
                if x1 >= x2 || y1 > y2 {
                    continue;
                }
                //     dy   [dx]
                //       x   x
                //       1   2
                //     ..#....1y
                // [dx].......  [dy]
                //     ......#2y
                //     .......
                //     #......  [dx]
                // [dy].......
                //     ....#..
                //     [dx] dy
                let dx = x2 - x1;
                let dy = y2 - y1;

                if let Some(x3) = x1.checked_sub(dy)
                    && self.get(x3, y1 + dx) == Position::Tree
                    && let Some(x4) = x2.checked_sub(dy)
                    && self.get(x4, y2 + dx) == Position::Tree
                {
                    squares += 1;
                }
            }
        }
        squares
    }
}

#[cfg(test)]
mod tests {
    use super::Forest;

    #[test]
    fn squares_0() {
        assert_eq!(
            Forest::from(
                "...
...
...",
            )
            .all_squares(),
            0
        );

        assert_eq!(
            Forest::from(
                "#..
...
...",
            )
            .all_squares(),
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
            .all_squares(),
            1
        );

        assert_eq!(
            Forest::from(
                ".#...
....#
.....
#....
...#."
            )
            .all_squares(),
            1
        );

        assert_eq!(
            Forest::from(
                "..#..
.....
#...#
.....
..#.."
            )
            .all_squares(),
            1
        );

        assert_eq!(
            Forest::from(
                "....#..
.......
#......
.......
......#
.......
..#...."
            )
            .all_squares(),
            1
        );
    }

    #[test]
    fn squares_6() {
        assert_eq!(
            Forest::from(
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            )
            .all_squares(),
            6
        );

        assert_eq!(
            Forest::from(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            )
            .all_squares(),
            6
        );
    }

    #[test]
    fn squares_5() {
        assert_eq!(
            Forest::from(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            )
            .all_squares(),
            5
        );
    }

    #[test]
    fn squares_196() {
        assert_eq!(
            Forest::from(
                "#######
#######
#######
#######
#######
#######
#######"
            )
            .all_squares(),
            196
        );
    }

    #[test]
    fn from_puzzle_input() {
        let forest = include_str!("input");

        assert_eq!(Forest::from(forest).all_squares(), 1968);
    }
}
