#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(super) enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Undetermined,
}

impl Color {
    fn to_char(self) -> char {
        match self {
            Color::Red => 'r',
            Color::Orange => 'o',
            Color::Yellow => 'y',
            Color::Green => 'g',
            Color::Blue => 'b',
            Color::Violet => 'v',
            Color::Undetermined => '?',
        }
    }

    pub(super) fn from_char(c: char) -> Self {
        match c {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            '?' => Color::Undetermined,
            _ => panic!("Character '{c}' is not a valid representation of a color"),
        }
    }

    fn is_undetermined(self) -> bool {
        matches!(self, Color::Undetermined)
    }
}
