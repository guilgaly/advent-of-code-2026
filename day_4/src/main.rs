use crate::Color::Unknown;
use Color::{B, G, O, R, V, Y};
use common::itertools::Itertools;
use common::time_execution;
use std::error::Error;
use strum::EnumIter;

static INPUT: &str = include_str!("input");

fn main() -> Result<(), Box<dyn Error>> {
    // e.g. read lines
    let barcodes = parse_barcodes(INPUT);

    let res1 = time_execution("Part 1", || part_1(&barcodes));
    println!("Part 1 result: {}", res1);

    let res2 = time_execution("Part 2", || part_2(&barcodes));
    println!("Part 2 result: {}", res2);

    Ok(())
}

fn part_1(barcodes: &[Vec<Color>]) -> usize {
    barcodes.iter().map(|barcode| pattern_length(barcode)).sum()
}

fn part_2(barcodes: &[Vec<Color>]) -> usize {
    let full_barcode: Vec<Color> = barcodes.iter().fold(Vec::new(), |mut acc, barcode| {
        acc.extend_from_slice(barcode);
        acc
    });
    pattern_length(&full_barcode)
}

fn pattern_length(barcode: &[Color]) -> usize {
    (1..barcode.len())
        .find(|i| has_pattern_length(barcode, *i))
        .unwrap_or(barcode.len())
}

fn has_pattern_length(barcode: &[Color], length: usize) -> bool {
    (0..length).all(|idx| {
        let mut target_color = Unknown;
        barcode.iter().skip(idx).step_by(length).all(|color| {
            let matches = *color == target_color || *color == Unknown || target_color == Unknown;
            if *color != Unknown {
                target_color = *color;
            }
            matches
        })
    })
}

#[derive(Hash, PartialEq, Eq, Clone, Copy, Debug, EnumIter)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
    Unknown,
}

fn parse_barcodes(input: &str) -> Vec<Vec<Color>> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    'r' => R,
                    'o' => O,
                    'y' => Y,
                    'g' => G,
                    'b' => B,
                    'v' => V,
                    _ => Unknown,
                })
                .collect_vec()
        })
        .collect_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pattern_length() {
        assert_eq!(pattern_length(&[R]), 1);
        assert_eq!(pattern_length(&[R, R, R, R]), 1);
        assert_eq!(pattern_length(&[R, G, B]), 3);
        assert_eq!(pattern_length(&[R, G, B, R, G, B, R, G, B, R]), 3);
        assert_eq!(pattern_length(&[R, G, B, R, G, B, R, G, B, R, G]), 3);
        assert_eq!(pattern_length(&[R, G, B, R, G, B, R, G, B, R, G, B]), 3);
    }
}
