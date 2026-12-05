use std::collections::HashSet;

const MAX_PRESS_COUNT: u8 = 3;

#[derive(Debug, Clone, Copy)]
pub enum Button {
    Append(u64),
    Mult(u64),
    Div(u64),
    Replace { this: u64, with: u64 },
    Oct,
    Bksp,
}

fn push(button: Button, display: u64) -> u64 {
    match button {
        Button::Append(a) => display * 10 + a,
        Button::Mult(a) => display * a,
        Button::Div(a) => display / a,
        Button::Replace { this, with } => {
            let mut new = 0;
            let Some(mut pow) = display.checked_ilog10() else {
                if this == 0 {
                    return with;
                } else {
                    return 0;
                }
            };
            let mut remainder = display;
            while pow != u32::MAX {
                let multiplier = 10u64.pow(pow);
                let popped = remainder / multiplier;
                remainder -= popped * multiplier;
                pow = pow.wrapping_sub(1);
                new *= 10;
                new += if popped == this { with } else { popped }
            }
            new
        }
        Button::Oct => {
            let mut new = 0;
            let mut remainder = display;
            for pos in (0..(display as f64).log(8.0).floor() as u32 + 1).rev() {
                let multiplier = 8u64.pow(pos);
                let pow = remainder / multiplier;
                remainder -= pow * multiplier;
                new *= 10;
                new += pow;
            }
            new
        }
        Button::Bksp => display / 10,
    }
}

fn dfs(possible_numbers: &mut HashSet<u64>, buttons: &[Button], display: u64, pressed_count: u8) {
    if pressed_count == MAX_PRESS_COUNT {
        possible_numbers.insert(display);
        return;
    }
    for &button in buttons {
        dfs(
            possible_numbers,
            buttons,
            push(button, display),
            pressed_count + 1,
        );
    }
}

fn part1(input: &str) -> usize {
    let buttons = input
        .split_whitespace()
        .map(|raw| {
            let strip = &raw[1..raw.len() - 1];
            let it = strip.chars();
            for (i, c) in it.enumerate() {
                match c {
                    '*' if i == 0 => return Button::Mult(strip[1..].parse().unwrap()),
                    '/' if i == 0 => return Button::Div(strip[1..].parse().unwrap()),
                    'o' if i == 0 => return Button::Oct,
                    'b' if i == 0 => return Button::Bksp,
                    '-' => {
                        return Button::Replace {
                            this: strip[..i].parse().unwrap(),
                            with: strip[i + 2..].parse().unwrap(),
                        };
                    }
                    _ => (),
                }
            }
            Button::Append(strip.parse().unwrap())
        })
        .collect::<Box<[_]>>();
    let mut possible_numbers = HashSet::new();
    dfs(&mut possible_numbers, &buttons, 0, 0);
    let mut a = possible_numbers.iter().copied().collect::<Vec<_>>();
    a.sort();
    println!("{:#?}", a);
    possible_numbers.into_iter().sum::<u64>() as usize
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
[9] [*9] [/2] [1->9] [oct] [bksp]",
        );
        assert_eq!(result, 4268);

        for i in 0..3000 {
            let expected = push(Button::Oct, i);
            let actual = format!("{i:o}").parse().unwrap();
            assert_eq!(expected, actual, "{i}: {expected} != {actual}");

            for this in 1..10 {
                for with in 1..10 {
                    if this == with {
                        continue;
                    }
                    let expected: u64 = i
                        .to_string()
                        .replace(&this.to_string(), &with.to_string())
                        .parse()
                        .unwrap();
                    let actual = push(Button::Replace { this, with }, i);
                    assert_eq!(expected, actual, "{i} ({this} -> {with}): {expected} != {actual}");
                }
            }
        }
    }
}
