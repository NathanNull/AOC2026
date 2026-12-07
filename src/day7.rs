use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use itertools::Itertools;
use smtlib::{
    Backend, Int, Model, SatResultWithModel, Solver, Sorted, Storage,
    backend::z3_binary::Z3Binary,
    terms::{Const, StaticSorted},
};

use crate::helpers::{grid::Point, parse::*};

#[derive(Debug)]
enum Description {
    At(Arc<str>, Point),
    From(Arc<str>, Point, Arc<str>),
    Between(Arc<str>, Arc<str>, Arc<str>),
}

pub fn main(input: String, #[allow(unused_variables)] pt1: bool) {
    let is_at = p_alnum() << p_regex(" is at ") & p_n::<i64>() << p_oneof([',']) & p_n::<i64>();
    let is_from = p_alnum() << p_regex(" is \\+?")
        & p_n::<i64>() << p_regex(",\\+?")
        & p_n::<i64>() << p_regex(" from ")
        & p_alnum();
    let is_bet = p_alnum() << p_regex(" is between ") & p_alnum() << p_regex(" and ") & p_alnum();
    let line = is_at.map(|(name, x, y)| Description::At(name, Point(x, y)))
        | is_from.map(|(name, x, y, base)| Description::From(name, Point(x, y), base))
        | is_bet.map(|(name, base1, base2)| Description::Between(name, base1, base2));

    let descs = line.sep_by(p_newline(), ..).parse_full(&input).unwrap();
    // println!("{descs:?}");

    // let st = Storage::new();
    // let mut solver = Solver::new(&st, Z3Binary::new("z3").unwrap()).unwrap();

    // let (svars, m) = solve_z3(&descs, &st, &mut solver);

    // for (name, (vx, vy)) in &svars {
    //     println!(
    //         "{} @ {},{}",
    //         name,
    //         m.eval(*vx).unwrap(),
    //         m.eval(*vy).unwrap()
    //     )
    // }
    let name = if pt1 { "SHOVEL" } else { "X" };
    // let (tx, ty) = svars.get(name).unwrap();
    // println!("Point: {},{}", m.eval(*tx).unwrap(), m.eval(*ty).unwrap());

    let (known_points, found_pos) = solve_constraints(&descs, name);

    println!("Found pos: {found_pos:?}");

    // for (name, point) in known_points {
    //     println!("Checking {name}={point:?}");
    //     let (tx, ty) = svars.get(&name).unwrap();
    //     assert_eq!(point.0, m.eval(*tx).unwrap().try_into().unwrap());
    //     assert_eq!(point.1, m.eval(*ty).unwrap().try_into().unwrap());
    // }
}

// Z3-based solver that doesn't actually work for some reason. Not entirely sure what's going on there.
// Gives different answers from the other function (among the points the other can find).
type ConstPoint<'a> = (Const<'a, Int<'a>>, Const<'a, Int<'a>>);
fn solve_z3<'a, B: Backend>(
    descs: &[Description],
    st: &'a Storage,
    solver: &mut Solver<'a, B>,
) -> (HashMap<Arc<str>, ConstPoint<'a>>, Model<'a>) {
    let mut vars = HashSet::new();
    for desc in descs {
        let names = match desc {
            Description::At(n, _) => vec![n],
            Description::From(a, _, b) => vec![a, b],
            Description::Between(a, b, c) => vec![a, b, c],
        };
        for name in names {
            vars.insert(name.clone());
        }
    }

    let mut svars = HashMap::new();
    for var in vars {
        let vx = Int::new_const(st, &format!("{var}_x"));
        let vy = Int::new_const(st, &format!("{var}_y"));
        svars.insert(var.clone(), (vx, vy));
    }

    for desc in descs {
        match desc {
            Description::At(name, point) => {
                let (nx, ny) = svars.get(name).unwrap();
                solver.assert(nx._eq(point.0)).unwrap();
                solver.assert(ny._eq(point.1)).unwrap();
            }
            Description::From(a, off, b) => {
                let (ax, ay) = svars.get(a).unwrap();
                let (bx, by) = svars.get(b).unwrap();
                solver.assert(ax._eq(*bx + off.0)).unwrap();
                solver.assert(ay._eq(*by + off.1)).unwrap();
            }
            Description::Between(mid, start, end) => {
                let (mx, my) = svars.get(mid).unwrap();
                let (sx, sy) = svars.get(start).unwrap();
                let (ex, ey) = svars.get(end).unwrap();

                solver.assert((2 * *mx)._eq(*sx + *ex)).unwrap();
                solver.assert((2 * *my)._eq(*sy + *ey)).unwrap();
            }
        }
    }

    match solver.check_sat_with_model() {
        Ok(SatResultWithModel::Sat(m)) => (svars, m),
        _ => panic!("fail :("),
    }
}

// TODO: remove this. It's just for debugging purposes.
const REL_SET: &[&str] = &["X", "BBPB", "NMFVVF", "HQTN", "JR", "HNMW"];

fn solve_constraints(
    descs: &[Description],
    target: &str,
) -> (HashMap<Arc<str>, Point>, Option<Point>) {
    let mut known_points = HashMap::new();
    let mut offsets: HashMap<Arc<str>, Vec<_>> = HashMap::new();
    let mut middles: HashMap<_, HashMap<_, Vec<_>>> = HashMap::new();
    let mut same_shift: HashMap<_, HashMap<_, Vec<_>>> = HashMap::new();

    for desc in descs {
        match desc {
            Description::At(name, point) => {
                known_points.insert(name.clone(), *point);
            }
            Description::From(name, point, base) => {
                for (b, n, p) in [(base, name, *point), (name, base, *point * -1)] {
                    let offs: &mut Vec<(Arc<str>, Point)> =
                        offsets.entry((*b).clone()).or_default();
                    offs.push(((*n).clone(), p));
                    let sames = offs
                        .iter()
                        .filter(|(sn, op)| *op == p && sn != n)
                        .cloned()
                        .collect_vec();
                    for (same, _) in sames {
                        if REL_SET.contains(&&**n) || REL_SET.contains(&&*same) {
                            println!("Identified same (off): {same}, {n}");
                        }
                        offsets
                            .entry((same).clone())
                            .or_default()
                            .push(((*n).clone(), Point::origin()));
                        offsets
                            .entry((*n).clone())
                            .or_default()
                            .push(((same).clone(), Point::origin()));
                    }
                }
            }
            Description::Between(name, b1, b2) => {
                for (b1, b2) in [(b1, b2), (b2, b1)] {
                    let m: &mut Vec<Arc<str>> = middles
                        .entry((*b1).clone())
                        .or_default()
                        .entry((*b2).clone())
                        .or_default();
                    m.push((*name).clone());
                    for ex_m in m {
                        if ex_m == name {
                            continue;
                        }
                        if REL_SET.contains(&&**ex_m) || REL_SET.contains(&&**name) {
                            println!("Identified same (mid): {ex_m}, {name}");
                        }
                        offsets
                            .entry((ex_m).clone())
                            .or_default()
                            .push(((name).clone(), Point::origin()));
                        offsets
                            .entry((name).clone())
                            .or_default()
                            .push(((ex_m).clone(), Point::origin()));
                    }
                    let s = same_shift
                        .entry((*b1).clone())
                        .or_default()
                        .entry((*name).clone())
                        .or_default();
                    s.push((*b2).clone());
                    for ex_m in s {
                        if ex_m == b2 {
                            continue;
                        }
                        if REL_SET.contains(&&**ex_m) || REL_SET.contains(&&**b2) {
                            println!("Identified same (edge): {ex_m}, {b2}");
                        }
                        offsets
                            .entry((ex_m).clone())
                            .or_default()
                            .push(((b2).clone(), Point::origin()));
                        offsets
                            .entry((b2).clone())
                            .or_default()
                            .push(((ex_m).clone(), Point::origin()));
                    }
                }
                // middles
                //     .entry((*b2).clone())
                //     .or_default()
                //     .entry((*b1).clone())
                //     .or_default()
                //     .push((*name).clone());

                // same_shift
                //     .entry((*b2).clone())
                //     .or_default()
                //     .entry((*name).clone())
                //     .or_default()
                //     .push((*b1).clone());
            }
        }
    }

    let mut to_explore = known_points.keys().cloned().collect_vec();
    let mut found_pos = None;
    while let Some(next) = to_explore.pop() {
        // println!("Exploring {next}");
        let &npos = known_points.get(&next).unwrap();
        if &*next == target {
            found_pos = Some(npos);
            break;
        }
        for (offset, dist) in offsets.get(&next).into_iter().flatten() {
            if known_points.insert(offset.clone(), npos + *dist).is_none() {
                to_explore.push(offset.clone());
            }
        }
        for (b2, middles) in middles.get(&next).into_iter().flatten() {
            let b2p = *match known_points.get(b2) {
                Some(p) => p,
                None => continue,
            };
            let mid = (npos + b2p) / 2;
            for m in middles {
                if known_points.insert(m.clone(), mid).is_none() {
                    to_explore.push(m.clone());
                }
            }
        }

        for (mid, sames) in same_shift.get(&next).into_iter().flatten() {
            let midp = *match known_points.get(mid) {
                Some(p) => p,
                None => continue,
            };
            let samep = midp + (midp - npos);
            for s in sames {
                if known_points.insert(s.clone(), samep).is_none() {
                    to_explore.push(s.clone());
                }
            }
        }
    }

    (known_points, found_pos)
}