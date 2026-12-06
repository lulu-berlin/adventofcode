use std::ops::Sub;

#[derive(Clone, Copy, Debug)]
pub(super) enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    const fn to_int(&self) -> usize {
        match self {
            Color::Red => 0,
            Color::Orange => 1,
            Color::Yellow => 2,
            Color::Green => 3,
            Color::Blue => 4,
            Color::Violet => 5,
        }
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

pub(super) fn distance_naive(from: Color, to: Color) -> usize {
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

pub(super) fn distance(from: Color, to: Color) -> usize {
    let from = from.to_int();
    let to = to.to_int();

    match ((6 - from) + to) % 6 {
        0 => 6,
        d => d,
    }
}
