use std::collections::HashMap;

advent_of_code::solution!(2);

fn gen_lookup() -> HashMap<char, HashMap<char, u64>> {
    HashMap::from([
        (
            'r',
            HashMap::from([('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5), ('r', 6)]),
        ),
        (
            'o',
            HashMap::from([('y', 1), ('g', 2), ('b', 3), ('v', 4), ('r', 5), ('o', 6)]),
        ),
        (
            'y',
            HashMap::from([('g', 1), ('b', 2), ('v', 3), ('r', 4), ('o', 5), ('y', 6)]),
        ),
        (
            'g',
            HashMap::from([('b', 1), ('v', 2), ('r', 3), ('o', 4), ('y', 5), ('g', 6)]),
        ),
        (
            'b',
            HashMap::from([('v', 1), ('r', 2), ('o', 3), ('y', 4), ('g', 5), ('b', 6)]),
        ),
        (
            'v',
            HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]),
        ),
    ])
}

pub fn part_one(input: &str) -> Option<u64> {
    let lookup = gen_lookup();
    let mut curr_pos = 'r';
    let mut cum = 0;

    let mut instructions = input.trim().chars();

    while let Some(instr) = instructions.next() {
        cum += lookup.get(&curr_pos).unwrap().get(&instr).unwrap();
        curr_pos = instr;
    }

    Some(cum)
}

pub fn part_two(input: &str) -> Option<u64> {
    let lookup = gen_lookup();

    let mut instr_count =
        input
            .trim()
            .chars()
            .fold(HashMap::new(), |mut map: HashMap<char, u64>, c| {
                *map.entry(c).or_default() += 1;
                map
            });

    let mut curr_wp = 'r';
    let mut cum = 0;
    while !instr_count.is_empty() {
        // find next best instruction to use
        let mut best_next = (None, 0);
        for k in instr_count.keys() {
            let &v = lookup.get(&curr_wp).unwrap().get(k).unwrap();
            if v > best_next.1 {
                best_next = (Some(*k), v);
            }
        }
        // go to it
        curr_wp = best_next.0.unwrap();
        cum += best_next.1;

        // loop that instr till all used
        // remove curr_wp from intr_count
        let count = instr_count.remove(&curr_wp).unwrap() - 1; // We used one instruction to get here
        cum += count * 6;
    }

    Some(cum)
}

#[cfg(test)]
mod tests {
    use super::*;

    mod test_part_one {
        use super::*;

        #[test]
        fn example_1() {
            let result = part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 1,
            ));
            assert_eq!(result, Some(11));
        }

        #[test]
        fn example_2() {
            let result = part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 2,
            ));
            assert_eq!(result, Some(30));
        }

        #[test]
        fn example_3() {
            let result = part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 3,
            ));
            assert_eq!(result, Some(35));
        }
    }

    mod test_part_two {
        use super::*;

        #[test]
        fn example_1() {
            let result = part_two(&advent_of_code::template::read_file_part(
                "examples", DAY, 4,
            ));
            assert_eq!(result, Some(33));
        }

        #[test]
        fn example_2() {
            let result = part_two(&advent_of_code::template::read_file_part(
                "examples", DAY, 5,
            ));
            assert_eq!(result, Some(55));
        }

        #[test]
        fn example_3() {
            let result = part_two(&advent_of_code::template::read_file_part(
                "examples", DAY, 6,
            ));
            assert_eq!(result, Some(103));
        }
    }
}
