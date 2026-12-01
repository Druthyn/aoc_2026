use std::collections::HashMap;

use itertools::Itertools;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let ids: Vec<_> = input.split_ascii_whitespace().collect();

    let mut map = HashMap::new();
    for id in ids {
        let v = match map.get(id) {
            Some(x) => x + 1,
            None => 1,
        };
        map.insert(id, v);
    }

    let mut count_vec = map.into_iter().collect_vec();
    count_vec.sort_by(|(_, a), (_, b)| b.cmp(a));
    let res = count_vec[0..3]
        .iter()
        .map(|a| a.0)
        .map(str::parse::<u64>)
        .collect::<Result<Vec<_>, _>>()
        .unwrap()
        .into_iter()
        .product();

    Some(res)
}

pub fn part_two(input: &str) -> Option<u64> {
    let ids: Vec<_> = input.split_ascii_whitespace().collect();

    let mut map = HashMap::new();
    for id in ids {
        let v = match map.get(id) {
            Some(x) => x + 1,
            None => 1,
        };
        map.insert(id, v);
    }

    let mut count_vec = map.into_iter().collect_vec();
    count_vec.sort_by(|(_, a), (_, b)| b.cmp(a));
    count_vec.reverse();
    let res = count_vec[0..3]
        .iter()
        .map(|a| a.0)
        .map(str::parse::<u64>)
        .collect::<Result<Vec<_>, _>>()
        .unwrap()
        .into_iter()
        .product();

    Some(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
