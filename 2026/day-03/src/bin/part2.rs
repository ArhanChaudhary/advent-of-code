fn part1(input: &str) -> usize {
    let grid = input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| {
                    if c == '#' {
                        true
                    } else if c == '.' {
                        false
                    } else {
                        unreachable!()
                    }
                })
                .collect::<Box<[_]>>()
        })
        .collect::<Box<[_]>>();
    let dim = grid.len();
    let mut count = 0;
    for (i, line) in grid.iter().enumerate() {
        for j in line
            .iter()
            .enumerate()
            .filter_map(|(j, &b)| if b { Some(j) } else { None })
        {
            for k in 1..std::cmp::min(dim - j, dim - i) {
                if grid[i][j + k] && grid[i + k][j] && grid[i + k][j + k] {
                    count += 1;
                }
            }
        }
    }
    count
}

fn part2(input: &str) -> usize {
    let grid = input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| {
                    if c == '#' {
                        true
                    } else if c == '.' {
                        false
                    } else {
                        unreachable!()
                    }
                })
                .collect::<Box<[_]>>()
        })
        .collect::<Box<[_]>>();
    let dim = grid.len();
    let mut count = part1(input);
    for (i, line) in grid.iter().enumerate() {
        for j in line
            .iter()
            .enumerate()
            .filter_map(|(j, &b)| if b { Some(j) } else { None })
        {
            for k in 1..std::cmp::min(dim - j, dim - i) {
                for l in 1..std::cmp::min(dim - j, dim - i) {
                    if i + l < i + k || (i + l == i + k && j + l < j - k) {
                        continue;
                    }
                    let thing = || -> Option<bool> {
                        Some(
                            *grid.get(i + k)?.get(j + l)?
                                && *grid.get(i + l)?.get(j - k)?
                                && *grid.get(i + k + l)?.get((j + l) - k)?,
                        )
                    };
                    if thing() == Some(true) {
                        println!("a: {i} {j} {k} {l}");
                        count += 1;
                    }
                }
            }
            for k in 1..std::cmp::min(dim - j, dim - i) {
                for l in 1..=std::cmp::min(j, dim - i) {
                    if i + l < i + k || (i + l == i + k && j - l < j + k) {
                        continue;
                    }
                    let thing = || -> Option<bool> {
                        Some(
                            *grid.get(i + k)?.get(j - l)?
                                && *grid.get(i + l)?.get(j + k)?
                                && *grid.get(i + k + l)?.get((j - l) + k)?,
                        )
                    };
                    if thing() == Some(true) {
                        println!("b: {i} {j} {k} {l}");
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn main() {
    let input = include_str!("./input.txt");
    let output = part2(input);
    dbg!(output);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[rustfmt::skip]
    fn part2_test() {
        let result = part2("\
#######
#######
#######
#######
#######
#######
#######
",
        );
        assert_eq!(result, 5);
    }
}
