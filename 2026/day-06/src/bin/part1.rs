fn extend(v: &mut Vec<Option<Vec<u64>>>, i: usize, mut op: impl FnMut(&mut Option<Vec<u64>>)) {
    if i >= v.len() {
        v.resize(i + 1, None);
    }
    op(&mut v[i]);
}

fn part1(input: &str) -> usize {
    let mut id_to_connections = vec![None];
    for line in input.lines() {
        let mut s = line.split('-');
        let from: u64 = s.next().unwrap().parse().unwrap();
        let tos = s.next().unwrap().split(',').map(|to| to.parse().unwrap());
        for to in tos {
            extend(&mut id_to_connections, from as usize, |adj| {
                adj.get_or_insert_default().push(to);
            });
            extend(&mut id_to_connections, to as usize, |adj| {
                adj.get_or_insert_default().push(from);
            });
        }
    }

    loop {
        match peel(id_to_connections) {
            Ok(new) => {
                id_to_connections = new;
            }
            Err(ans) => {
                break ans as usize;
            }
        }
    }
}

fn peel(itcc: Vec<Option<Vec<u64>>>) -> Result<Vec<Option<Vec<u64>>>, u64> {
    let mut new = itcc.clone();
    enum S {
        Waiting,
        Found(u64),
        Ignore,
    }
    // take the grid, remove all nodes without 4 neighbors repeatedly
    // this code sucks and is shit 
    let mut s = S::Waiting;
    for (id, maybe_connections) in itcc.iter().enumerate() {
        let Some(connections) = maybe_connections else {
            continue;
        };
        let neighbors_count = connections.len();
        if neighbors_count != 4 && neighbors_count != 0 {
            for &connection in connections {
                if let Some(n) = &mut new[connection as usize] {
                    n.retain(|&neighbor| neighbor != id as u64);
                }
            }
            new[id].as_mut().unwrap().clear();
        }
        if neighbors_count == 4 {
            s = match s {
                S::Waiting => S::Found(id as u64),
                S::Found(_) | S::Ignore => S::Ignore,
            }
        }
    }
    if let S::Found(ans) = s {
        Err(ans)
    } else {
        Ok(new)
    }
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
