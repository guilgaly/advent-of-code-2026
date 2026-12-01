use common::itertools::Itertools;
use std::collections::HashMap;
use std::error::Error;

static INPUT: &str = include_str!("input");

fn main() -> Result<(), Box<dyn Error>> {
    let lines = INPUT
        .lines()
        .map(|line| line.parse())
        .collect::<Result<Vec<u64>, _>>()?;

    let (res1, res2) = part_1_and_2(&lines);
    println!("Part 1 result: {}", res1);
    println!("Part 2 result: {}", res2);

    Ok(())
}

fn part_1_and_2(lines: &[u64]) -> (u64, u64) {
    let sorted_by_freq = lines
        .into_iter()
        .fold(HashMap::<u64, u64>::new(), |mut map, &val| {
            map.entry(val).and_modify(|freq| *freq += 1).or_insert(1);
            map
        })
        .into_iter()
        .sorted_by_key(|&(_, v)| v)
        .map(|(k, _)| k)
        .collect_vec();
    (
        sorted_by_freq.iter().tail(3).product(),
        sorted_by_freq.iter().take(3).product(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1_and_2() {
        let test_input = [
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        let (res1, res2) = part_1_and_2(&test_input);
        assert_eq!(res1, 186276);
        assert_eq!(res2, 193050);
    }
}
