use std::ops::Sub;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    pub(super) const fn to_int(self) -> usize {
        match self {
            Color::Red => 0,
            Color::Orange => 1,
            Color::Yellow => 2,
            Color::Green => 3,
            Color::Blue => 4,
            Color::Violet => 5,
        }
    }

    pub(super) const fn to_char(self) -> char {
        match self {
            Color::Red => 'r',
            Color::Orange => 'o',
            Color::Yellow => 'y',
            Color::Green => 'g',
            Color::Blue => 'b',
            Color::Violet => 'v',
        }
    }

    pub(super) fn iter_forward(self) -> impl Iterator<Item = Color> {
        let mut current_color = self;

        std::iter::from_fn(move || {
            let n = (current_color.to_int() + 1) % 6;
            let next = Some(current_color);
            current_color = Color::from(n);
            next
        })
    }

    pub(super) fn iter_backwards(self) -> impl Iterator<Item = Color> {
        let mut current_color = self;

        std::iter::from_fn(move || {
            let n = (current_color.to_int() + 5) % 6;
            let next = Some(current_color);
            current_color = Color::from(n);
            next
        })
    }
}

impl From<usize> for Color {
    fn from(value: usize) -> Self {
        match value % 6 {
            0 => Color::Red,
            1 => Color::Orange,
            2 => Color::Yellow,
            3 => Color::Green,
            4 => Color::Blue,
            5 => Color::Violet,
            _ => unreachable!(),
        }
    }
}

impl From<char> for Color {
    fn from(c: char) -> Self {
        dbg!(c);
        match c {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!("Can't parse color."),
        }
    }
}

impl Sub for Color {
    type Output = usize;

    fn sub(self, from: Self) -> Self::Output {
        distance(from, self)
    }
}

pub(super) fn _distance_naive(from: Color, to: Color) -> usize {
    match (from, to) {
        (Color::Red, Color::Red) => 6,
        (Color::Red, Color::Orange) => 1,
        (Color::Red, Color::Yellow) => 2,
        (Color::Red, Color::Green) => 3,
        (Color::Red, Color::Blue) => 4,
        (Color::Red, Color::Violet) => 5,
        (Color::Orange, Color::Red) => 5,
        (Color::Orange, Color::Orange) => 6,
        (Color::Orange, Color::Yellow) => 1,
        (Color::Orange, Color::Green) => 2,
        (Color::Orange, Color::Blue) => 3,
        (Color::Orange, Color::Violet) => 4,
        (Color::Yellow, Color::Red) => 4,
        (Color::Yellow, Color::Orange) => 5,
        (Color::Yellow, Color::Yellow) => 6,
        (Color::Yellow, Color::Green) => 1,
        (Color::Yellow, Color::Blue) => 2,
        (Color::Yellow, Color::Violet) => 3,
        (Color::Green, Color::Red) => 3,
        (Color::Green, Color::Orange) => 4,
        (Color::Green, Color::Yellow) => 5,
        (Color::Green, Color::Green) => 6,
        (Color::Green, Color::Blue) => 1,
        (Color::Green, Color::Violet) => 2,
        (Color::Blue, Color::Red) => 2,
        (Color::Blue, Color::Orange) => 3,
        (Color::Blue, Color::Yellow) => 4,
        (Color::Blue, Color::Green) => 5,
        (Color::Blue, Color::Blue) => 6,
        (Color::Blue, Color::Violet) => 1,
        (Color::Violet, Color::Red) => 1,
        (Color::Violet, Color::Orange) => 2,
        (Color::Violet, Color::Yellow) => 3,
        (Color::Violet, Color::Green) => 4,
        (Color::Violet, Color::Blue) => 5,
        (Color::Violet, Color::Violet) => 6,
    }
}

fn distance(from: Color, to: Color) -> usize {
    let from = from.to_int();
    let to = to.to_int();

    match ((6 - from) + to) % 6 {
        0 => 6,
        d => d,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_parity() {
        for from in 0..6 {
            let from = Color::from(from);
            for to in 0..6 {
                let to = Color::from(to);
                assert_eq!(_distance_naive(from, to), distance(from, to));
            }
        }
    }

    #[test]
    fn iter_forward() {
        let mut iter = Color::Red.iter_forward();

        assert_eq!(iter.next(), Some(Color::Red));
        assert_eq!(iter.next(), Some(Color::Orange));
        assert_eq!(iter.next(), Some(Color::Yellow));
        assert_eq!(iter.next(), Some(Color::Green));
        assert_eq!(iter.next(), Some(Color::Blue));
        assert_eq!(iter.next(), Some(Color::Violet));
        assert_eq!(iter.next(), Some(Color::Red));

        let mut iter = Color::Orange.iter_forward();

        assert_eq!(iter.next(), Some(Color::Orange));
        assert_eq!(iter.next(), Some(Color::Yellow));
        assert_eq!(iter.next(), Some(Color::Green));
        assert_eq!(iter.next(), Some(Color::Blue));
        assert_eq!(iter.next(), Some(Color::Violet));
        assert_eq!(iter.next(), Some(Color::Red));
        assert_eq!(iter.next(), Some(Color::Orange));

        let mut iter = Color::Yellow.iter_forward();

        assert_eq!(iter.next(), Some(Color::Yellow));
        assert_eq!(iter.next(), Some(Color::Green));
        assert_eq!(iter.next(), Some(Color::Blue));
        assert_eq!(iter.next(), Some(Color::Violet));
        assert_eq!(iter.next(), Some(Color::Red));
        assert_eq!(iter.next(), Some(Color::Orange));
        assert_eq!(iter.next(), Some(Color::Yellow));

        let mut iter = Color::Green.iter_forward();

        assert_eq!(iter.next(), Some(Color::Green));
        assert_eq!(iter.next(), Some(Color::Blue));
        assert_eq!(iter.next(), Some(Color::Violet));
        assert_eq!(iter.next(), Some(Color::Red));
        assert_eq!(iter.next(), Some(Color::Orange));
        assert_eq!(iter.next(), Some(Color::Yellow));
        assert_eq!(iter.next(), Some(Color::Green));

        let mut iter = Color::Blue.iter_forward();

        assert_eq!(iter.next(), Some(Color::Blue));
        assert_eq!(iter.next(), Some(Color::Violet));
        assert_eq!(iter.next(), Some(Color::Red));
        assert_eq!(iter.next(), Some(Color::Orange));
        assert_eq!(iter.next(), Some(Color::Yellow));
        assert_eq!(iter.next(), Some(Color::Green));
        assert_eq!(iter.next(), Some(Color::Blue));

        let mut iter = Color::Violet.iter_forward();

        assert_eq!(iter.next(), Some(Color::Violet));
        assert_eq!(iter.next(), Some(Color::Red));
        assert_eq!(iter.next(), Some(Color::Orange));
        assert_eq!(iter.next(), Some(Color::Yellow));
        assert_eq!(iter.next(), Some(Color::Green));
        assert_eq!(iter.next(), Some(Color::Blue));
        assert_eq!(iter.next(), Some(Color::Violet));
    }

    #[test]
    fn iter_backwards() {
        let mut iter = Color::Red.iter_backwards();

        assert_eq!(iter.next(), Some(Color::Red));
        assert_eq!(iter.next(), Some(Color::Violet));
        assert_eq!(iter.next(), Some(Color::Blue));
        assert_eq!(iter.next(), Some(Color::Green));
        assert_eq!(iter.next(), Some(Color::Yellow));
        assert_eq!(iter.next(), Some(Color::Orange));
        assert_eq!(iter.next(), Some(Color::Red));

        let mut iter = Color::Violet.iter_backwards();

        assert_eq!(iter.next(), Some(Color::Violet));
        assert_eq!(iter.next(), Some(Color::Blue));
        assert_eq!(iter.next(), Some(Color::Green));
        assert_eq!(iter.next(), Some(Color::Yellow));
        assert_eq!(iter.next(), Some(Color::Orange));
        assert_eq!(iter.next(), Some(Color::Red));
        assert_eq!(iter.next(), Some(Color::Violet));

        let mut iter = Color::Blue.iter_backwards();

        assert_eq!(iter.next(), Some(Color::Blue));
        assert_eq!(iter.next(), Some(Color::Green));
        assert_eq!(iter.next(), Some(Color::Yellow));
        assert_eq!(iter.next(), Some(Color::Orange));
        assert_eq!(iter.next(), Some(Color::Red));
        assert_eq!(iter.next(), Some(Color::Violet));
        assert_eq!(iter.next(), Some(Color::Blue));

        let mut iter = Color::Green.iter_backwards();

        assert_eq!(iter.next(), Some(Color::Green));
        assert_eq!(iter.next(), Some(Color::Yellow));
        assert_eq!(iter.next(), Some(Color::Orange));
        assert_eq!(iter.next(), Some(Color::Red));
        assert_eq!(iter.next(), Some(Color::Violet));
        assert_eq!(iter.next(), Some(Color::Blue));
        assert_eq!(iter.next(), Some(Color::Green));

        let mut iter = Color::Yellow.iter_backwards();

        assert_eq!(iter.next(), Some(Color::Yellow));
        assert_eq!(iter.next(), Some(Color::Orange));
        assert_eq!(iter.next(), Some(Color::Red));
        assert_eq!(iter.next(), Some(Color::Violet));
        assert_eq!(iter.next(), Some(Color::Blue));
        assert_eq!(iter.next(), Some(Color::Green));
        assert_eq!(iter.next(), Some(Color::Yellow));

        let mut iter = Color::Orange.iter_backwards();

        assert_eq!(iter.next(), Some(Color::Orange));
        assert_eq!(iter.next(), Some(Color::Red));
        assert_eq!(iter.next(), Some(Color::Violet));
        assert_eq!(iter.next(), Some(Color::Blue));
        assert_eq!(iter.next(), Some(Color::Green));
        assert_eq!(iter.next(), Some(Color::Yellow));
        assert_eq!(iter.next(), Some(Color::Orange));
    }
}
