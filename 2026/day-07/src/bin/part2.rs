use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Ord, Eq, Hash)]
enum Location<'a, 'b> {
    At(i64, i64),
    Offset(&'a str, i64, i64),
    // true -> outside
    PowLine(&'a str, &'b str, i64, i64),
}

fn part2(input: &str) -> (i64, i64) {
    let mut coords: HashMap<&str, HashSet<Location<'_, '_>>> = HashMap::new();
    for line in input.lines() {
        let mut words = line.split_whitespace();
        let name = words.next().unwrap();
        assert_eq!(words.next().unwrap(), "is");
        let d = words.next().unwrap();
        if d == "at" {
            let mut at = words.next().unwrap().split(',');
            let location = Location::At(
                at.next().unwrap().parse::<i64>().unwrap(),
                at.next().unwrap().parse::<i64>().unwrap(),
            );
            coords.entry(name).or_default().insert(location);
        } else if d == "between" {
            let from = words.next().unwrap();
            assert_eq!(words.next().unwrap(), "and");
            let to = words.next().unwrap();
            let location = Location::PowLine(from, to, 1, 2);
            coords.entry(name).or_default().insert(location);
            // from -- name -- to
            let location = Location::PowLine(to, name, 2, 1);
            coords.entry(from).or_default().insert(location);
            let location = Location::PowLine(from, name, 2, 1);
            coords.entry(to).or_default().insert(location);
        } else {
            let mut offset = d.split(',');
            let x = offset.next().unwrap().parse::<i64>().unwrap();
            let y = offset.next().unwrap().parse::<i64>().unwrap();
            assert_eq!(words.next().unwrap(), "from");
            let from = words.next().unwrap();
            let location = Location::Offset(from, x, y);
            coords.entry(name).or_default().insert(location);
            let location = Location::Offset(name, -x, -y);
            coords.entry(from).or_default().insert(location);
        };
    }

    dbg!(&coords);

    'between: loop {
        for &coord in coords.get("X").unwrap() {
            if let Location::At(x, y) = coord {
                break 'between (x, y);
            }
        }
        coords = iter(coords);
        // println!("{:?}", "OK");
        // dbg!(&coords);
    }
}

fn iter<'a>(
    coords: HashMap<&'a str, HashSet<Location<'a, 'a>>>,
) -> HashMap<&'a str, HashSet<Location<'a, 'a>>> {
    let mut new = coords.clone();
    let mut c = 0;
    for (&name, locations) in coords.iter() {
        for &location in locations {
            match location {
                Location::At(x, y) => {
                    new.entry(name).or_default().insert(Location::At(x, y));
                    // break;
                }
                Location::Offset(from, x, y) => {
                    if let Some(e) = coords.get(from) {
                        for e in e {
                            if let Location::At(org_x, org_y) = e {
                                c += 1;
                                let location = Location::At(org_x + x, org_y + y);
                                new.entry(name).or_default().insert(location);
                                // new.insert(name, HashSet::from([location]));
                                // break;
                            }
                        }
                    }
                }
                // 2 + 6 *
                Location::PowLine(from, to, num, den) => {
                    if let Some(from_constraints) = coords.get(from)
                        && let Some(to_constraints) = coords.get(to)
                    {
                        for &from_constraint in from_constraints {
                            for &to_constraint in to_constraints {
                                if let Location::At(from_x, from_y) = from_constraint
                                    && let Location::At(to_x, to_y) = to_constraint
                                {
                                    let location = Location::At(
                                        from_x + ((to_x - from_x) * num).checked_div(den).unwrap(),
                                        from_y + ((to_y - from_y) * num).checked_div(den).unwrap(),
                                    );
                                    c += 1;
                                    // println!(
                                    //     "HELLO: {:?} {from_x},{from_y} -> {to_x},{to_y} with {num} {den} = {location:?}",
                                    //     name
                                    // );
                                    new.entry(name).or_default().insert(location);
                                    // new.insert(name, HashSet::from([location]));
                                    // break;
                                }
                            }
                        }

                        for (a_constraint, n) in from_constraints
                            .iter()
                            .copied()
                            .zip(std::iter::repeat(from))
                            .chain(to_constraints.iter().copied().zip(std::iter::repeat(to)))
                        {
                            if let Location::PowLine(from2, to2, num2, den2) = a_constraint
                                && from2 == from
                            {
                                fn simp(a: i64, b: i64) -> (i64, i64) {
                                    let sign = a.signum() * b.signum();
                                    let gcd = num_integer::gcd(a, b);
                                    (a / gcd * sign, (b / gcd).abs())
                                }

                                let mut p1 = [name, from, to];
                                let mut p2 = [n, from2, to2];
                                p1.sort();
                                p2.sort();
                                if p1 == p2 {
                                    continue;
                                }

                                let new_num = num.checked_mul(num2).unwrap();
                                let new_den = den.checked_mul(den2).unwrap();

                                let num = new_num;
                                let den = new_den;
                                let (num, den) = simp(num, den);
                                if (name != to2 || num != den) && (from2 != to2 || num != 0 || den != 0) {
                                    // println!("{num} {den}");
                                    // if num == 0 && den == 0 {
                                    //     panic!();
                                    // }
                                    let location = Location::PowLine(from2, to2, num, den);
                                    new.entry(name).or_default().insert(location);
                                }

                                // let num = new_den + new_num;
                                // let den = new_num;
                                let num = new_den;
                                let den = new_den - new_num;
                                let (num, den) = simp(num, den);
                                if (from2 != to2 || num != den) && (to2 != name || num != 0 || den != 0) {
                                    // println!("{num} {den}");
                                    // if num == 0 && den == 0 {
                                    //     panic!();
                                    // }

                                    // IDEA: powline should instead just be relative to the midpoint
                                    
                                    let location = Location::PowLine(to2, name, num, den);
                                    println!("{name} (A) is appending {location:?} to {from2} ({new_num} {new_den})");
                                    new.entry(from2).or_default().insert(location);
                                }

                                let num = new_den;
                                let den = new_den - new_num;
                                let (num, den) = simp(num, den);
                                if (to2 != from2 || num != den) && (from2 != name || num != 0 || den != 0) {
                                    // println!("{num} {den}");
                                    // if num == 0 && den == 0 {
                                    //     panic!();
                                    // }
                                    let location = Location::PowLine(from2, name, num, den);
                                    println!("{name} (B) is appending {location:?} to {to2} ({new_num} {new_den})");
                                    new.entry(to2).or_default().insert(location);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    eprintln!("{:?}", c);
    println!("{:#?}", new);
    new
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
B is at 2,2
D is at 8,8
C is between X and D
B is between X and C",
        );
        assert_eq!(result, (0, 0));
        panic!();
    }
}
