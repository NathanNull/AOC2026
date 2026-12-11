use std::collections::{HashMap, HashSet};

use crate::helpers::parse::*;

pub fn main(input: String, #[allow(unused_variables)] pt1: bool) {
    let operand = p_n::<i64>().map(Some) | p_regex("acc").map(|_| None);
    let line = p_regex("acc = ") >> operand.clone()
        & (p_oneof([' ']) >> p_bool('+', ['-']) << p_oneof([' ']))
        & operand
        & (p_regex(" if acc ") >> p_bool('>', ['<']) << p_oneof([' ']) & p_n::<i64>()).maybe();
    let parser = line.sep_by(p_newline(), ..);
    let instrs = parser.parse_full(&input).unwrap();

    if pt1 {
        let mut acc = 2026;
        for (lhs, add, rhs, cond) in instrs {
            if let Some((gt, val)) = cond
                && if gt { acc <= val } else { acc >= val }
            {
                continue;
            }
            acc = eval_op(lhs, add, rhs, acc);
        }
        println!("Final val: {acc}");
    } else {
        let n_choices = instrs.iter().filter(|(_, _, _, c)| c.is_some()).count();
        println!("choices: {n_choices}");
        // 128266496858668 is too low, wtf
        println!("Vals(1): {}", get_ids(&instrs, 2026));
        // println!(
        //     "Vals: {}",
        //     get_ids_rev(&instrs, 2026, &mut HashMap::new()).len()
        // )
    }
}

type Cond = Option<(bool, i64)>;
fn get_ids_rev(
    ops: &[(Option<i64>, bool, Option<i64>, Cond)],
    target: i64,
    cache: &mut HashMap<(usize, i64), HashSet<i64>>,
) -> HashSet<i64> {
    if let Some(cached) = cache.get(&(ops.len(), target)) {
        println!("Cache hit!"); // cache doesn't do anything apparently :(
        return cached.clone();
    }

    if ops.len() == 90 {
        println!("yay {}", ops.len());
    }

    let (lhs, add, rhs, cond) = match ops.last() {
        Some(l) => *l,
        None => return HashSet::from_iter([target]),
    };

    let fail_case = if cond.is_some_and(|(gt, val)| (gt && target <= val) || (!gt && target >= val))
    {
        HashSet::from_iter([target])
    } else {
        HashSet::new()
    };

    let success_val = match (lhs, rhs) {
        (None, None) => {
            if target == 0 {
                todo!()
            } else {
                return fail_case;
            }
        }
        (Some(lhs), Some(rhs)) => {
            if target == (if add { lhs + rhs } else { lhs - rhs }) {
                todo!()
            } else {
                return fail_case;
            }
        }
        (None, Some(mut lhs)) => {
            if !add {
                lhs *= -1
            }
            target - lhs
        }
        (Some(rhs), None) => {
            if add {
                target - rhs
            } else {
                rhs - target
            }
        }
    };

    let prec_vals = if let Some((gt, val)) = cond {
        let mut res = vec![];
        if (gt && success_val > val) || (!gt && success_val < val) {
            res.push(success_val);
        }
        if (gt && target <= val) || (!gt && target >= val) {
            res.push(target);
        }
        res
    } else {
        vec![success_val]
    };

    let ret = HashSet::from_iter(
        prec_vals
            .into_iter()
            .flat_map(|v| get_ids_rev(&ops[0..ops.len() - 1], v, cache)),
    );
    cache.insert((ops.len(), target), ret.clone());
    ret
}

fn get_ids(ops: &[(Option<i64>, bool, Option<i64>, Cond)], target: i64) -> usize {
    let mut ranges = HashMap::from_iter([((i64::MIN, i64::MAX), 1)]);
    for (i, &(lhs, add, rhs, cond)) in ops.iter().enumerate() {
        let mut new_ranges = HashMap::new();
        for ((min, max), count) in ranges {
            if min == max {
                let res = eval_op(lhs, add, rhs, min);
                *new_ranges.entry((res, res)).or_default() += count;
            } else if let Some((gt, val)) = cond {
                match (min <= val, max >= val, gt) {
                    (false, _, true) | (_, false, false) => {
                        // println!("case 1 {min} {max} {val}");
                        *new_ranges
                            .entry(eval_op_range(lhs, add, rhs, min, max))
                            .or_default() += count;
                    }
                    (false, _, false) | (_, false, true) => {
                        // println!("case 2 {min} {max} {val}");
                        *new_ranges.entry((min, max)).or_default() += count;
                    }
                    (true, true, true) => {
                        // println!("case 3 {min} {max} {val}");
                        *new_ranges.entry((min, val)).or_default() += count;
                        if max > val {
                            *new_ranges
                                .entry(eval_op_range(lhs, add, rhs, val + 1, max))
                                .or_default() += count;
                        }
                    }
                    (true, true, false) => {
                        // println!("case 4 {min} {max} {val}");
                        *new_ranges.entry((val, max)).or_default() += count;
                        if min < val {
                            *new_ranges
                                .entry(eval_op_range(lhs, add, rhs, min, val - 1))
                                .or_default() += count;
                        }
                    }
                }
            } else {
                *new_ranges
                    .entry(eval_op_range(lhs, add, rhs, min, max))
                    .or_default() += count;
            }
        }
        new_ranges.remove(&(i64::MAX, i64::MAX));
        new_ranges.remove(&(i64::MIN, i64::MIN));
        ranges = new_ranges;

        // println!(
        //     "yeah {i}/{} ({}) {lhs:?} {add} {rhs:?} {cond:?}",
        //     ops.len(),
        //     ranges.values().sum::<usize>()
        // );
        // println!("{ranges:?}\n\n");
    }

    ranges
        .into_iter()
        .filter(|&((min, max), _)| min <= target && max >= target)
        .map(|(_, count)| count)
        .sum()
}

fn eval_op(lhs: Option<i64>, add: bool, rhs: Option<i64>, acc: i64) -> i64 {
    let lhs = lhs.unwrap_or(acc);
    let rhs = rhs.unwrap_or(acc);
    if add {
        lhs.saturating_add(rhs)
    } else {
        lhs.saturating_sub(rhs)
    }
}

fn eval_op_range(lhs: Option<i64>, add: bool, rhs: Option<i64>, min: i64, max: i64) -> (i64, i64) {
    assert!(min <= max, "{min} should be lt {max}");
    let r_min = eval_op(lhs, add, rhs, min);
    let r_max = eval_op(lhs, add, rhs, max);
    (r_min.min(r_max), r_min.max(r_max))
}
