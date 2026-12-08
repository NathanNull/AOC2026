use std::{collections::HashMap, sync::Arc};

use crate::helpers::{grid::Point, matrix::RowReduction, parse::*};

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
    let target = if pt1 { "SHOVEL" } else { "X" };

    let mut vars = HashMap::new();
    for desc in &descs {
        let names = match desc {
            Description::At(n, _) => vec![n],
            Description::From(a, _, b) => vec![a, b],
            Description::Between(a, b, c) => vec![a, b, c],
        };
        for name in names {
            if !vars.contains_key(name) {
                vars.insert(name.clone(), vars.len());
            }
        }
    }

    let mut xcons = vec![];
    let mut ycons = vec![];
    for desc in &descs {
        let [xc, yc] = match desc {
            Description::At(name, point) => {
                let mut xc = vec![0.; vars.len()];
                let mut yc = vec![0.; vars.len()];
                xc[*vars.get(name).unwrap()] = 1.;
                yc[*vars.get(name).unwrap()] = 1.;
                xc.push(point.0 as f32);
                yc.push(point.1 as f32);
                [xc, yc]
            }
            Description::From(a, point, b) => {
                let mut xc = vec![0.; vars.len()];
                let mut yc = vec![0.; vars.len()];
                xc[*vars.get(a).unwrap()] = 1.;
                yc[*vars.get(a).unwrap()] = 1.;
                xc[*vars.get(b).unwrap()] = -1.;
                yc[*vars.get(b).unwrap()] = -1.;
                xc.push(point.0 as f32);
                yc.push(point.1 as f32);
                [xc, yc]
            }
            Description::Between(mid, a, b) => {
                let mut xc = vec![0.; vars.len()];
                let mut yc = vec![0.; vars.len()];
                xc[*vars.get(a).unwrap()] = 1.;
                yc[*vars.get(a).unwrap()] = 1.;
                xc[*vars.get(b).unwrap()] = 1.;
                yc[*vars.get(b).unwrap()] = 1.;
                xc[*vars.get(mid).unwrap()] = -2.;
                yc[*vars.get(mid).unwrap()] = -2.;
                xc.push(0.);
                yc.push(0.);
                [xc, yc]
            }
        };
        xcons.push(xc);
        ycons.push(yc);
    }

    xcons.reduce_to_rref();
    ycons.reduce_to_rref();

    let mut px = None;
    'line: for line in xcons {
        let mut one_pos = None;
        for (i, v) in line.iter().enumerate().rev().skip(1).rev() {
            match *v {
                0. => (),
                1. if one_pos.is_none() => one_pos = Some(i),
                _ => {
                    continue 'line;
                }
            }
        }
        if let Some(p) = one_pos {
            let (name, _) = vars.iter().find(|(_, b)| **b == p).unwrap();
            if &**name == target {
                px = line.last().copied();
                break;
            }
        }
    }
    let mut py = None;
    'line: for line in ycons {
        let mut one_pos = None;
        for (i, v) in line.iter().enumerate().rev().skip(1).rev() {
            match *v {
                0. => (),
                1. if one_pos.is_none() => one_pos = Some(i),
                _ => {
                    continue 'line;
                }
            }
        }
        if let Some(p) = one_pos {
            let (name, _) = vars.iter().find(|(_, b)| **b == p).unwrap();
            if &**name == target {
                py = line.last().copied();
                break;
            }
        }
    }

    println!(
        "Point found is {:?}",
        px.and_then(|x| py.map(|y| Point(x as i64, y as i64)))
    );
}
