use itertools::Itertools;
use std::cmp::Reverse;
use std::env;

const EXAMPLE: &str = include_str!("example.txt");
const INPUT: &str = include_str!("input.txt");

fn main() {
    let use_example = env::args().any(|arg| arg == "--example" || arg == "-e");
    let input = if use_example { EXAMPLE } else { INPUT };

    println!("part 1: {}", part1(input));
    println!("part 2: {}", part2(input));
}

fn count_inputs(input: &str) -> Vec<(i64, usize)> {
    input.lines()
         .map(|line| line.trim().parse::<i64>().unwrap())
         .counts()
         .into_iter()
         .sorted_by_key(|&(id, count)| (Reverse(count), id))
         .collect()
}

fn part1(input: &str) -> u64 {
    count_inputs(input)
        .iter()
        .take(3)
        .map(|&(id, _)| id as u64)
        .product()
}

fn part2(input: &str) -> u64 {
    count_inputs(input)
        .iter()
        .rev()
        .take(3)
        .map(|&(id, _)| id as u64)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
