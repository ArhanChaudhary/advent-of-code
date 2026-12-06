use std::{
    collections::{HashMap, VecDeque, hash_map::Entry},
    process::id,
};

fn extend(v: &mut Vec<Option<Vec<u64>>>, i: usize, mut op: impl FnMut(&mut Option<Vec<u64>>)) {
    if i >= v.len() {
        v.resize(i + 1, None);
    }
    op(&mut v[i]);
}

#[derive(Clone, Copy)]
struct FixedNode {
    id: u64,
    x: u64,
    y: u64,
}

fn part2(input: &str, fixed_nodes: &[FixedNode], solve: u64) -> (i64, i64) {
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
    // println!(
    //     "{:?}",
    //     id_to_connections
    //         .iter()
    //         .enumerate()
    //         .filter(|(j, i)| i.as_ref().is_some_and(|c| c.len() == 2))
    //         .map(|(j, _)| j)
    //         .collect::<Vec<_>>(),
    // );
    // let ts: [u64; 3] =
    //     std::array::from_fn(|i| taxi_dist(&id_to_connections, solve, fixed_nodes[i].id));
    let ts = fixed_nodes
        .iter()
        .map(|fixed_node| taxi_dist(&id_to_connections, solve, fixed_node.id))
        .collect::<Vec<_>>();
    for x in 1i64..1000 {
        'outer: for y in 1i64..1000 {
            for (&t, fixed_node) in ts.iter().zip(fixed_nodes) {
                if x.abs_diff(fixed_node.x as i64) + y.abs_diff(fixed_node.y as i64) != t {
                    continue 'outer;
                }
            }
            println!("({x}, {y})");
        }
    }
    panic!();
    // panic!();
    // dfs(
    //     fixed_nodes,
    //     dbg!(std::array::from_fn(|i| taxi_dist(&id_to_connections, solve, fixed_nodes[i].id))),
    //     0,
    //     None,
    //     None,
    // )
    // .unwrap()
}

fn dfs(
    fixed_nodes: [FixedNode; 3],
    ts: [u64; 3],
    i: usize,
    maybe_reg_constraint: Option<i64>,
    maybe_comp_constraint: Option<i64>,
) -> Option<(i64, i64)> {
    if i == 3 {
        // x + y = A
        // x - y = B
        // x = (A + B) / 2
        // y = y = (A - B) / 2
        if let Some(a) = maybe_reg_constraint
            && let Some(b) = maybe_comp_constraint
        {
            let ans = Some(((a + b) / 2, (a - b) / 2));
            println!("{:?}", ans.unwrap());
        }
        return None;
    }
    for m in [-1, 1] {
        let try_constraint = fixed_nodes[i].x as i64 + fixed_nodes[i].y as i64 + (ts[i] as i64 * m);
        if maybe_reg_constraint.is_none_or(|reg_constraint| reg_constraint == try_constraint)
            && let Some(ans) = dfs(
                fixed_nodes,
                ts,
                i + 1,
                Some(try_constraint),
                maybe_comp_constraint,
            )
        {
            return Some(ans);
        }
    }
    for m in [-1, 1] {
        let try_constraint = fixed_nodes[i].x as i64 - fixed_nodes[i].y as i64 + (ts[i] as i64 * m);
        if maybe_comp_constraint.is_none_or(|comp_constraint| comp_constraint == try_constraint)
            && let Some(ans) = dfs(
                fixed_nodes,
                ts,
                i + 1,
                maybe_reg_constraint,
                Some(try_constraint),
            )
        {
            return Some(ans);
        }
    }
    None
}

fn taxi_dist(itcc: &[Option<Vec<u64>>], id1: u64, id2: u64) -> u64 {
    let mut queue = VecDeque::new();
    queue.push_back(id1);
    let mut id_to_taxi_dist = HashMap::new();
    id_to_taxi_dist.insert(id1, 0);

    loop {
        let Some(id) = queue.pop_front() else {
            panic!();
        };
        let dist = *id_to_taxi_dist.get(&id).unwrap();
        if id == id2 {
            break dist;
        }
        for &connection in itcc[id as usize].iter().flatten() {
            match id_to_taxi_dist.entry(connection) {
                Entry::Occupied(_) => (),
                Entry::Vacant(vacant_entry) => {
                    vacant_entry.insert(dist + 1);
                    queue.push_back(connection);
                }
            }
        }
    }
}

fn main() {
    let input = include_str!("./input.txt");
    // for i in 1..=2026 {
    part2(
        input,
        &[
            FixedNode {
                id: 1,
                x: 47,
                y: 30,
            },
            FixedNode {
                id: 2,
                x: 29,
                y: 59,
            },
            FixedNode {
                id: 3,
                x: 56,
                y: 35,
            },
            FixedNode {
                id: 4,
                x: 58,
                y: 52,
            },
            FixedNode {
                id: 10,
                x: 55,
                y: 50,
            },
            FixedNode {
                id: 39,
                x: 44,
                y: 31,
            },
            FixedNode {
                id: 815,
                x: 41,
                y: 33,
            },
            // FixedNode {
            //     id: 816,
            //     x: 52,
            //     y: 51,
            // },
            // FixedNode {
            //     id: 821,
            //     x: 31,
            //     y: 31,
            // },
            // FixedNode {
            //     id: 825,
            //     x: 44,
            //     y: 33,
            // },
            // FixedNode {
            //     id: 826,
            //     x: 53,
            //     y: 35,
            // },
            // FixedNode {
            //     id: 832,
            //     x: 54,
            //     y: 45,
            // },
            // FixedNode {
            //     id: 837,
            //     x: 54,
            //     y: 61,
            // },
            // FixedNode {
            //     id: 838,
            //     x: 31,
            //     y: 27,
            // },
            // FixedNode {
            //     id: 839,
            //     x: 30,
            //     y: 33,
            // },
        ],
        2026,
    );
    // }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[rustfmt::skip]
    fn part2_test() {
        let result = part2("\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
&[
    FixedNode {
        id: 1,
        x: 11,
        y: 20,
    },
    FixedNode {
        id: 2,
        x: 10,
        y: 22,
    },
    FixedNode {
        id: 3,
        x: 12,
        y: 20,
    },
],
7
        );
        assert_eq!(result, (12, 22));
    }
}
