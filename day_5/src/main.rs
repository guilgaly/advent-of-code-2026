use common::itertools::Itertools;
use common::maplit::hashset;
use common::time_execution;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let res1 = time_execution("Part 1", || part_1());
    println!("Part 1 result: {}", res1);

    let res2 = time_execution("Part 2", || part_2());
    println!("Part 2 result: {}", res2);

    Ok(())
}

fn part_1() -> usize {
    let mut possible_values = hashset! { 0 };
    for _ in 0..3 {
        let previous_values = possible_values.iter().copied().collect_vec();
        for previous_value in previous_values {
            for new_value in press_any_button(previous_value) {
                possible_values.insert(new_value);
            }
        }
    }
    possible_values.iter().sum()
}

fn part_2() -> usize {
    let mut possible_values = hashset! { 0 };
    loop {
        let previous_values = possible_values.iter().copied().collect_vec();
        for previous_value in previous_values.iter() {
            for new_value in press_any_button(*previous_value) {
                if new_value <= 9999 {
                    possible_values.insert(new_value);
                }
            }
        }
        if possible_values.len() == previous_values.len() {
            break;
        }
    }
    possible_values.iter().sum()
}

// [*9] [bksp] [oct] [/2] [9] [0->1] [*7] [5] [1->9]
fn press_any_button(prev: usize) -> Vec<usize> {
    vec![
        // [*9]
        prev * 9,
        // [bksp]
        bksp(prev),
        // [oct]
        oct(prev),
        // [/2]
        prev / 2,
        // [9]
        format!("{}9", prev).parse::<usize>().unwrap(),
        // [0->1]
        replace(prev, '0', '1'),
        // [*7]
        prev * 7,
        // [5]
        format!("{}5", prev).parse::<usize>().unwrap(),
        // [1->9]
        replace(prev, '1', '9'),
    ]
}

fn bksp(value: usize) -> usize {
    let str = value.to_string();
    let cut_str = &str[0..str.len() - 1];
    if cut_str.len() == 0 {
        0
    } else {
        cut_str.parse::<usize>().unwrap()
    }
}

fn oct(value: usize) -> usize {
    format!("{value:o}").parse::<usize>().unwrap()
}

fn replace(value: usize, from: char, to: char) -> usize {
    value
        .to_string()
        .chars()
        .map(|c| if c == from { to } else { c })
        .collect::<String>()
        .parse::<usize>()
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keys() {
        assert_eq!(bksp(26), 2);
        assert_eq!(bksp(9), 0);
        assert_eq!(bksp(0), 0);
        assert_eq!(bksp(12345), 1234);
        assert_eq!(oct(123), 173);
        assert_eq!(oct(173), 255);
        assert_eq!(replace(101, '1', '8'), 808);
    }
}
