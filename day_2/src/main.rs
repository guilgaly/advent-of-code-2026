use Waypoint::{Blue, Green, Orange, Red, Violet, Yellow};
use common::time_execution;
use std::error::Error;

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
    // Count each instruction type
    let mut instructions = InstructionsMap::new();
    for instruction in program.iter() {
        instructions.increment(instruction);
    }

    let mut current_point = Red;
    let mut total_distance = 0;
    while !instructions.is_empty() {
        // Find instruction to execute
        let mut instruction = current_point;
        while instructions.get(&instruction) == 0 {
            instruction = instruction.prev();
        }
        // Execute it
        total_distance += current_point.distance_to(&instruction);
        instructions.decrement(&instruction);
        current_point = instruction;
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

#[derive(Hash, PartialEq, Eq, Clone, Copy, Debug)]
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

#[derive(Debug)]
struct InstructionsMap {
    red: usize,
    orange: usize,
    yellow: usize,
    green: usize,
    blue: usize,
    violet: usize,
}
impl InstructionsMap {
    fn new() -> InstructionsMap {
        InstructionsMap { red: 0, orange: 0, yellow: 0, green: 0, blue: 0, violet: 0 }
    }
    fn get(&self, instruction: &Waypoint) -> usize {
        match instruction {
            Red => self.red,
            Orange => self.orange,
            Yellow => self.yellow,
            Green => self.green,
            Blue => self.blue,
            Violet => self.violet,
        }
    }
    fn increment(&mut self, instruction: &Waypoint) {
        match instruction {
            Red => self.red += 1,
            Orange => self.orange += 1,
            Yellow => self.yellow += 1,
            Green => self.green += 1,
            Blue => self.blue += 1,
            Violet => self.violet += 1,
        }
    }
    fn decrement(&mut self, instruction: &Waypoint) {
        match instruction {
            Red => self.red -= 1,
            Orange => self.orange -= 1,
            Yellow => self.yellow -= 1,
            Green => self.green -= 1,
            Blue => self.blue -= 1,
            Violet => self.violet -= 1,
        }
    }
    fn is_empty(&self) -> bool {
        self.red == 0
            && self.orange == 0
            && self.yellow == 0
            && self.green == 0
            && self.blue == 0
            && self.violet == 0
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
