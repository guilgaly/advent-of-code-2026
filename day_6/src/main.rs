use common::itertools::Itertools;
use common::sscanf::sscanf;
use std::collections::{HashMap, HashSet};
use std::error::Error;

static INPUT: &str = include_str!("input");

fn main() -> Result<(), Box<dyn Error>> {
    // e.g. parse lines with sscanf
    let lights_with_connections = INPUT
        .lines()
        .map(|line| {
            sscanf!(line, "{usize}-{str}")
                .and_then(|(from, tos)| {
                    tos.split(',')
                        .map(|to| to.parse::<usize>().ok())
                        .collect::<Option<Vec<usize>>>()
                        .map(|parsed_tos| (from, parsed_tos))
                })
                .ok_or(format!("Invalid input \"{}\"", line))
        })
        .collect::<Result<Vec<_>, _>>()?;

    let res1 = part_1(&lights_with_connections);
    println!("Part 1 result: {}", res1);

    let res2 = part_2(&lights_with_connections);
    println!("Part 2 result: {:?}", res2);

    Ok(())
}

fn part_1(lights_with_connections: &[(usize, Vec<usize>)]) -> usize {
    let grid = create_grid(lights_with_connections);
    grid[grid.len() / 2][grid.len() / 2]
}

fn part_2(lights_with_connections: &[(usize, Vec<usize>)]) -> (i64, i64) {
    let mut grid = create_grid(lights_with_connections);
    let length = grid.len();

    let transform =
        |prev: &Vec<Vec<usize>>, f: &dyn Fn(usize, usize) -> (usize, usize)| {
            let mut new = vec![vec![0; length]; length];
            for y in 0..length {
                for x in 0..length {
                    let (prev_x, prev_y) = f(x, y);
                    new[y][x] = prev[prev_y][prev_x];
                }
            }
            new
        };
    let rotate = |prev: &Vec<Vec<usize>>| transform(prev, &|x, y| (length - y - 1, x));
    let flip = |prev: &Vec<Vec<usize>>, flip_x: bool, flip_y: bool| {
        transform(prev, &|x, y| {
            (
                if flip_x { length - x - 1 } else { x },
                if flip_y { length - y - 1 } else { y },
            )
        })
    };

    let find_light = |g: &Vec<Vec<usize>>, id: usize| {
        for y in 0..length {
            for x in 0..length {
                if g[y][x] == id {
                    return (x, y);
                }
            }
        }
        panic!();
    };

    for _ in 0..4 {
        for g in [
            &grid,
            &flip(&grid, true, false),
            &flip(&grid, false, true),
            &flip(&grid, true, true),
        ] {
            let (x1, y1) = find_light(g, 1);
            let x_offset = 47 - (x1 as i64);
            let y_offset = 30 - (y1 as i64);

            let (x2, y2) = find_light(g, 2);
            if (x2 as i64) + x_offset == 29 && (y2 as i64) + y_offset == 59 {
                let (x2026, y2026) = find_light(g, 2026);
                return ((x2026 as i64) + x_offset, (y2026 as i64) + y_offset);
            }
        }
        grid = rotate(&grid);
    }

    panic!();
}

fn create_grid(lights_with_connections: &[(usize, Vec<usize>)]) -> Vec<Vec<usize>> {
    let mut all_connections: HashMap<usize, Vec<usize>> = HashMap::new();
    for (light, connections) in lights_with_connections.iter() {
        all_connections
            .entry(*light)
            .or_insert_with(Vec::new)
            .append(&mut connections.clone());
        for connection in connections.iter() {
            all_connections
                .entry(*connection)
                .or_insert_with(Vec::new)
                .push(*light);
        }
    }

    // Create square grid
    let length = all_connections.keys().len().isqrt();
    let mut result = vec![vec![0; length]; length];

    // Set first corner
    result[0][0] = all_connections
        .iter()
        .filter_map(|(light, connections)| {
            if connections.len() == 2 {
                Some(*light)
            } else {
                None
            }
        })
        .next()
        .unwrap();

    for y in 0..length {
        for x in 0..length {
            if y != 0 || x != 0 {
                let mut possible_lights = if x == 0 {
                    all_connections[&result[y - 1][0]].clone()
                } else if y == 0 {
                    all_connections[&result[0][x - 1]].clone()
                } else {
                    all_connections[&result[y - 1][x]]
                        .iter()
                        .filter(|l| all_connections[&result[y][x - 1]].contains(l))
                        .copied()
                        .collect_vec()
                };
                let neighbors_count = if (x, y) == (length - 1, 0)
                    || (x, y) == (0, length - 1)
                    || (x, y) == (length - 1, length - 1)
                {
                    2
                } else if x == 0 || x == length - 1 || y == 0 || y == length - 1 {
                    3
                } else {
                    4
                };
                possible_lights = possible_lights
                    .iter()
                    .filter(|l| all_connections[l].len() == neighbors_count)
                    .copied()
                    .collect_vec();
                possible_lights = possible_lights
                    .iter()
                    .filter(|l| !result.iter().any(|line| line.contains(l)))
                    .copied()
                    .collect_vec();
                result[y][x] = possible_lights.iter().next().unwrap().clone();
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let test_input = [
            (7, vec![8]),
            (6, vec![9, 8]),
            (1, vec![4, 6]),
            (5, vec![7, 6, 2]),
            (9, vec![2, 4]),
            (3, vec![1]),
            (8, vec![3]),
        ];
        assert_eq!(part_1(&test_input), 6);
    }
}
