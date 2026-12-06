fn part1(input: &str) -> usize {
    todo!();
}

fn main() {
    let input = include_str!("./input.txt");
    let output = part1(input);
    dbg!(output);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[rustfmt::skip]
    fn part1_test() {
        let result = part1("\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
        );
        assert_eq!(result, 6);
    }
}
