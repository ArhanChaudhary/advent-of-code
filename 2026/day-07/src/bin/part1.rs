use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
enum Location<'a, 'b> {
    At(i64, i64),
    Offset(&'a str, i64, i64),
    Between(&'a str, &'b str),
}

fn part1(input: &str) -> (i64, i64) {
    let mut coords = HashMap::new();
    for line in input.lines() {
        let mut words = line.split_whitespace();
        let name = words.next().unwrap();
        assert_eq!(words.next().unwrap(), "is");
        let d = words.next().unwrap();
        let location = if d == "at" {
            let mut at = words.next().unwrap().split(',');
            Location::At(
                at.next().unwrap().parse::<i64>().unwrap(),
                at.next().unwrap().parse::<i64>().unwrap(),
            )
        } else if d == "between" {
            let from = words.next().unwrap();
            assert_eq!(words.next().unwrap(), "and");
            let to = words.next().unwrap();
            Location::Between(from, to)
        } else {
            let mut offset = d.split(',');
            let x = offset.next().unwrap().parse::<i64>().unwrap();
            let y = offset.next().unwrap().parse::<i64>().unwrap();
            assert_eq!(words.next().unwrap(), "from");
            let from = words.next().unwrap();
            Location::Offset(from, x, y)
        };
        coords.insert(name, location);
    }

    loop {
        if let Location::At(x, y) = *coords.get("SHOVEL").unwrap() {
            break (x, y);
        }
        coords = iter(coords);
    }
}

fn iter<'a, 'b, 'c>(
    coords: HashMap<&'a str, Location<'b, 'c>>,
) -> HashMap<&'a str, Location<'b, 'c>> {
    let mut new = coords.clone();
    for (&name, &location) in coords.iter() {
        match location {
            Location::At(x, y) => {
                new.insert(name, Location::At(x, y));
            }
            Location::Offset(from, x, y) => {
                if let Some(&e) = coords.get(from)
                    && let Location::At(org_x, org_y) = e
                {
                    new.insert(name, Location::At(org_x + x, org_y + y));
                }
            }
            Location::Between(from, to) => {
                if let Some(&e) = coords.get(from)
                    && let Location::At(from_x, from_y) = e
                    && let Some(&g) = coords.get(to)
                    && let Location::At(to_x, to_y) = g
                {
                    new.insert(name, Location::At((from_x + to_x) / 2, (from_y + to_y) / 2));
                }
            }
        }
    }
    new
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
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B",
        );
        assert_eq!(result, (10185,13797));
    }
}
