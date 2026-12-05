use common::itertools::Itertools;
use common::time_execution;
use std::error::Error;

static INPUT: &str = include_str!("input");

fn main() -> Result<(), Box<dyn Error>> {
    let forest = parse_forest(INPUT);

    let res1 = time_execution("Part 1", || part_1(&forest));
    println!("Part 1 result: {}", res1);

    let res2 = time_execution("Part 2", || part_2(&forest));
    println!("Part 2 result: {}", res2);

    Ok(())
}

fn part_1(forest: &Vec<Vec<bool>>) -> usize {
    let height = forest.len();
    let width = forest[0].len();

    let mut squares = 0;
    for y in 0..(height - 1) {
        for x in 0..(width - 1) {
            if forest[y][x] {
                let max_square_height = height - y - 1;
                let max_square_width = width - x - 1;
                let max_length = usize::min(max_square_height, max_square_width);
                for length in 1..=max_length {
                    if forest[y + length][x]
                        && forest[y][x + length]
                        && forest[y + length][x + length]
                    {
                        squares += 1;
                    }
                }
            }
        }
    }
    squares
}

fn part_2(forest: &Vec<Vec<bool>>) -> usize {
    let height = forest.len();
    let width = forest[0].len();

    let mut squares = 0;
    for y in 0..(height - 1) {
        for x in 0..(width - 1) {
            if forest[y][x] {
                // for the same square as in part 1:
                // - (x1,y1)  is top right
                // - (x2,y2)  is bottom right
                // - (x3,y3)  is bottom left
                // Then we rotate it clockwise by strictly less than 90°, by exploring all possible
                // positions for (x1,y1) and filtering anything that puts one of the other points
                // outside the valid area.
                for y1 in y..height {
                    for x1 in (x + 1)..width {
                        let y2 = y1 + x1 - x;
                        let y3 = y + x1 - x;
                        if (y2 < height) &&
                            /* x2 >= 0 */ (x1 + y >= y1) &&
                            /* x3 >= 0 */ (x + y >= y1)
                        {
                            let x2 = x1 + y - y1;
                            let x3 = x + y - y1;
                            if forest[y1][x1] && forest[y2][x2] && forest[y3][x3] {
                                squares += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    squares
}

fn parse_forest(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect_vec())
        .collect_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        assert_eq!(
            part_1(&parse_forest(
                "#...#
.....
.....
.....
#...#"
            )),
            1
        );
        assert_eq!(
            part_1(&parse_forest(
                ".#..#
.....
.....
.#..#
....."
            )),
            1
        );
        assert_eq!(
            part_1(&parse_forest(
                ".....
.....
.##..
.##..
....."
            )),
            1
        );
        assert_eq!(
            part_1(&parse_forest(
                "#..#
.##.
.##.
#..#"
            )),
            2
        );
        assert_eq!(
            part_1(&parse_forest(
                "#...#
.....
..#.#
.....
#.#.#"
            )),
            2
        );
        assert_eq!(
            part_1(&parse_forest(
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
            )),
            2
        );
        assert_eq!(
            part_1(&parse_forest(
                ".##..
.##.#
.....
#.##.
..##."
            )),
            2
        );
        assert_eq!(
            part_1(&parse_forest(
                "#.#.#
.....
#.#.#
.....
#.#.#"
            )),
            5
        );
        assert_eq!(
            part_1(&parse_forest(
                "#####
#####
#####
#####
#####"
            )),
            30
        );
    }

    #[test]
    fn test_part_2() {
        assert_eq!(
            part_2(&parse_forest(
                "#...#
.....
.....
.....
#...#"
            )),
            1
        );
        assert_eq!(
            part_2(&parse_forest(
                ".#...
....#
.....
#....
...#."
            )),
            1
        );
        assert_eq!(
            part_2(&parse_forest(
                "..#..
.....
#...#
.....
..#.."
            )),
            1
        );
        assert_eq!(
            part_2(&parse_forest(
                "....#..
.......
#......
.......
......#
.......
..#...."
            )),
            1
        );
        assert_eq!(
            part_2(&parse_forest(
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            )),
            6
        );
        assert_eq!(
            part_2(&parse_forest(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            )),
            6
        );
        assert_eq!(
            part_2(&parse_forest(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            )),
            5
        );
        assert_eq!(
            part_2(&parse_forest(
                "#######
#######
#######
#######
#######
#######
#######"
            )),
            196
        );
    }
}
