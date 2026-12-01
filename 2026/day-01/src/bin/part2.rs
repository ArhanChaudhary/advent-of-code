use std::collections::HashMap;

fn main() {
    let input = include_str!("./input.txt");
    let output = part1(input);
    dbg!(output);
}

fn part1(input: &str) -> u64 {
    let mut a = HashMap::<u64, u64>::new();
    for line in input.lines() {
        let i: u64 = line.parse().unwrap();
        a.entry(i).and_modify(|c| *c += 1).or_insert(1);
    }
    let mut b = a.into_iter().collect::<Vec<_>>();
    b.sort_unstable_by_key(|(_, count)| std::cmp::Reverse(*count));
    b.into_iter().take(3).fold(1u64, |acc, (d, _)| acc * d)
}

fn part2(input: &str) -> u64 {
    let mut a = HashMap::<u64, u64>::new();
    for line in input.lines() {
        let i: u64 = line.parse().unwrap();
        a.entry(i).and_modify(|c| *c += 1).or_insert(1);
    }
    let mut b = a.into_iter().collect::<Vec<_>>();
    b.sort_unstable_by_key(|(_, count)| *count);
    b.into_iter().take(3).fold(1u64, |acc, (d, _)| acc * d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_test() {
        let result = part1(
            "57
            57
            55
            57
            76
            78
            57
            45
            43
            78
            43
            76
            43
            78
            57
            45
            57
            76
            43
            43
            76",
        );
        assert_eq!(result, 142);
    }
}
