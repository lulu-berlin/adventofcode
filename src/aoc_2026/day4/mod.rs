use std::ops::ControlFlow;

mod color;
mod part1;
mod part2;

use color::Color;

fn required_instructions(barcode: &[Color]) -> usize {
    (1..barcode.len())
        .find(|&len| {
            (0..len).all(|i| {
                matches!(
                    barcode.iter().copied().skip(i).step_by(len).try_fold(
                        Color::Undetermined,
                        |last_color, color| match (last_color, color) {
                            (Color::Undetermined, color) => ControlFlow::Continue(color),
                            (last_color, Color::Undetermined) => {
                                ControlFlow::Continue(last_color)
                            }
                            (last_color, color) => {
                                if last_color == color {
                                    ControlFlow::Continue(last_color)
                                } else {
                                    ControlFlow::Break(last_color)
                                }
                            }
                        }
                    ),
                    ControlFlow::Continue(_),
                )
            })
        })
        .unwrap_or(barcode.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_required_instructions() {
        assert_eq!(
            required_instructions(&[
                Color::Red,
                Color::Green,
                Color::Blue,
                Color::Red,
                Color::Green,
                Color::Blue,
                Color::Red,
                Color::Green,
                Color::Blue,
                Color::Red
            ]),
            3
        );

        assert_eq!(
            required_instructions(&[Color::Undetermined, Color::Red, Color::Violet]),
            2
        );

        assert_eq!(
            required_instructions(&[
                Color::Orange,
                Color::Undetermined,
                Color::Undetermined,
                Color::Violet,
                Color::Undetermined,
                Color::Undetermined,
                Color::Undetermined,
                Color::Yellow
            ]),
            5
        );

        assert_eq!(
            required_instructions(&[
                Color::Undetermined,
                Color::Undetermined,
                Color::Blue,
                Color::Green,
                Color::Undetermined,
                Color::Violet,
                Color::Undetermined,
                Color::Undetermined,
            ]),
            4
        );

        assert_eq!(
            required_instructions(&[
                Color::Undetermined,
                Color::Undetermined,
                Color::Blue,
                Color::Undetermined,
                Color::Undetermined,
                Color::Undetermined,
                Color::Undetermined,
                Color::Undetermined,
            ]),
            1
        );

        assert_eq!(
            required_instructions(&[
                Color::Undetermined,
                Color::Undetermined,
                Color::Undetermined,
            ]),
            1
        );
    }
}
