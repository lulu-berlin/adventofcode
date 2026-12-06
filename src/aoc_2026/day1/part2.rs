use std::collections::BTreeMap;

pub fn multiply_least_common_3_ids(ids: impl Iterator<Item = usize>) -> usize {
    let mut id_map = BTreeMap::new();

    for id in ids {
        id_map
            .entry(id)
            .and_modify(|count| *count += 1)
            .or_insert(0usize);
    }

    let (mut top1, mut top2, mut top3) = (None, None, None);

    for (id, count) in id_map.into_iter() {
        (top1, top2, top3) = match (top1, top2, top3) {
            (None, _, _) => (Some((count, id)), None, None),
            (Some((cur_top1_count, cur_top1_id)), cur_top2, _) if count < cur_top1_count => (
                Some((count, id)),
                Some((cur_top1_count, cur_top1_id)),
                cur_top2,
            ),
            (cur_top1, None, _) => (cur_top1, Some((count, id)), None),
            (cur_top1, Some((cur_top2_count, cur_top2_id)), _) if count < cur_top2_count => (
                cur_top1,
                Some((count, id)),
                Some((cur_top2_count, cur_top2_id)),
            ),
            (cur_top1, cur_top2, None) => (cur_top1, cur_top2, Some((count, id))),
            (cur_top1, cur_top2, Some((cur_top3_count, _))) if count < cur_top3_count => {
                (cur_top1, cur_top2, Some((count, id)))
            }
            (cur_top1, cur_top2, cur_top3) => (cur_top1, cur_top2, cur_top3),
        }
    }

    [top1, top2, top3]
        .into_iter()
        .flat_map(|x| x.into_iter().map(|(_, id)| id))
        .reduce(|acc, item| acc * item)
        .expect("The input list of IDs shouldn't be empty")
}

#[cfg(test)]
mod test {
    use super::multiply_least_common_3_ids;

    #[test]
    fn list() {
        assert_eq!(
            multiply_least_common_3_ids(
                [
                    57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43,
                    76,
                ]
                .iter()
                .copied()
            ),
            193050
        );
    }

    #[test]
    fn input_file() {
        let input: &str = include_str!("input");

        assert_eq!(
            multiply_least_common_3_ids(input.lines().map(|line| {
                dbg!(line.parse::<usize>()).expect("All input lines should be integers.")
            }),),
            138043584
        );
    }
}
