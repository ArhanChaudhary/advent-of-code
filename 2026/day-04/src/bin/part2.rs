const Q: u64 = 0;
const R: u64 = 1;
const O: u64 = 2;
const Y: u64 = 3;
const G: u64 = 4;
const B: u64 = 5;
const V: u64 = 6;

fn solve(v: &[u64], scratch: &mut [u64]) -> usize {
    'outer: for min in 1..=v.len() {
        scratch.fill(0);
        for chunk in v.chunks(min) {
            for (i, &c) in chunk.iter().enumerate() {
                if c == Q {
                    continue;
                }
                if scratch[i] == Q {
                    scratch[i] = c;
                } else if scratch[i] == c {
                    // maps onto self
                } else {
                    // conflict
                    continue 'outer;
                }
            }
        }
        return min;
    }
    panic!();
}

fn part2(input: &str) -> usize {
    let mut count = 0usize;
    let mut scratch = vec![0; 2000].into_boxed_slice();
    // for line in input.lines() {
    //
    //     count += s;
    // }
    let v = input
        .chars()
        .filter_map(|c| {
            if c == '\n' {
                None
            } else {
                Some(match c {
                    '?' => Q,
                    'r' => R,
                    'o' => O,
                    'y' => Y,
                    'g' => G,
                    'b' => B,
                    'v' => V,
                    _ => unreachable!(),
                })
            }
        })
        .collect::<Box<[u64]>>();
    scratch.fill(0);
    let s = solve(&v, &mut scratch);
    println!("{s}");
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
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???",
        );
        assert_eq!(result, 16);
    }
}
