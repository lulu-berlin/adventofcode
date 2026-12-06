mod color;
mod part1;

#[cfg(test)]
mod tests {
    use super::color::*;

    #[test]
    fn distance_parity() {
        for from in 0..6 {
            let from = Color::from(from);
            for to in 0..6 {
                let to = Color::from(to);
                assert_eq!(distance_naive(from, to), distance(from, to));
            }
        }
    }
}
