use Waypoint::{Blue, Green, Orange, Red, Violet, Yellow};
use common::time_execution;
use std::collections::HashMap;
use std::error::Error;
use strum::EnumIter;
use strum::IntoEnumIterator;

static INPUT: &str = include_str!("input");

fn main() -> Result<(), Box<dyn Error>> {
    // e.g. read lines
    let program = parse_input(INPUT.lines().next().unwrap())?;

    let res1 = time_execution("Part 1", || part_1(&program));
    println!("Part 1 result: {}", res1);

    let res2 = time_execution("Part 2", || part_2(&program));
    println!("Part 2 result: {}", res2);

    Ok(())
}

fn part_1(program: &[Waypoint]) -> usize {
    let mut current_point = Red;
    let mut total_distance = 0;
    for instruction in program.iter() {
        total_distance += current_point.distance_to(instruction);
        current_point = *instruction;
    }
    total_distance
}

fn part_2(program: &[Waypoint]) -> usize {
    let mut instructions = HashMap::<Waypoint, usize>::new();
    for wp in Waypoint::iter() {
        instructions.insert(wp.clone(), program.iter().filter(|&&i| i == wp).count());
    }

    let mut current_point = Red;
    let mut total_distance = 0;
    while instructions.values().any(|&i| i > 0) {
        // Find instruction to execute
        let mut instruction = current_point;
        let mut instruction_count;
        loop {
            instruction_count = instructions.get_mut(&instruction).unwrap();
            if *instruction_count > 0 {
                break;
            } else {
                instruction = instruction.prev();
            }
        }
        // Execute it
        total_distance += current_point.distance_to(&instruction);
        current_point = instruction;
        *instruction_count -= 1;
    }

    total_distance
}

fn parse_input(input: &str) -> Result<Vec<Waypoint>, String> {
    input
        .chars()
        .map(|c| match c {
            'r' => Ok(Red),
            'o' => Ok(Orange),
            'y' => Ok(Yellow),
            'g' => Ok(Green),
            'b' => Ok(Blue),
            'v' => Ok(Violet),
            _ => Err(format!("Invalid input: {}", c)),
        })
        .collect::<Result<Vec<_>, _>>()
}

#[derive(Hash, PartialEq, Eq, Clone, Copy, Debug, EnumIter)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}
impl Waypoint {
    fn distance_to(&self, other: &Self) -> usize {
        match self {
            Red => match other {
                Orange => 1,
                Yellow => 2,
                Green => 3,
                Blue => 4,
                Violet => 5,
                Red => 6,
            },
            Orange => match other {
                Yellow => 1,
                Green => 2,
                Blue => 3,
                Violet => 4,
                Red => 5,
                Orange => 6,
            },
            Yellow => match other {
                Green => 1,
                Blue => 2,
                Violet => 3,
                Red => 4,
                Orange => 5,
                Yellow => 6,
            },
            Green => match other {
                Blue => 1,
                Violet => 2,
                Red => 3,
                Orange => 4,
                Yellow => 5,
                Green => 6,
            },
            Blue => match other {
                Violet => 1,
                Red => 2,
                Orange => 3,
                Yellow => 4,
                Green => 5,
                Blue => 6,
            },
            Violet => match other {
                Red => 1,
                Orange => 2,
                Yellow => 3,
                Green => 4,
                Blue => 5,
                Violet => 6,
            },
        }
    }
    fn prev(&self) -> Waypoint {
        match self {
            Red => Violet,
            Orange => Red,
            Yellow => Orange,
            Green => Yellow,
            Blue => Green,
            Violet => Blue,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(&parse_input("roygbv").unwrap()), 11);
        assert_eq!(part_1(&parse_input("vbgyor").unwrap()), 30);
        assert_eq!(part_1(&parse_input("vvvvvv").unwrap()), 35);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(&parse_input("vrvbvg").unwrap()), 33);
        assert_eq!(part_2(&parse_input("groovyyoyo").unwrap()), 55);
        assert_eq!(part_2(&parse_input("roygbvroygbvroygbv").unwrap()), 103);
    }
}
