use crate::helpers::parse::*;
use itertools::Itertools;
use std::collections::HashMap;

const COLORS: &str = "roygbv";

pub fn main(input: String, #[allow(unused_variables)] pt1: bool) {
    let parser =
        p_oneof(COLORS.chars()).map(|c| COLORS.chars().position(|cl| cl == c).unwrap() as i32) * ..;
    let input = parser.parse_full(&input).unwrap();

    if pt1 {
        let pos = get_dist(input);
        println!("total distance {pos}");
        return;
    }

    let mut counts = HashMap::new();
    for inst in input {
        *counts.entry(inst).or_default() += 1;
    }

    // Start w/ R (since that's distance 6), then go backward through VBGYO
    let insts = [0]
        .into_iter()
        .chain((1..6).rev())
        .flat_map(|i| {
            [i].into_iter()
                .cycle()
                .take(counts.get(&i).copied().unwrap_or_default())
        })
        .collect_vec();
    println!("best dist {}", get_dist(insts));
}

fn get_dist(insts: Vec<i32>) -> i32 {
    let mut pos = 0;
    for inst in insts {
        let offset = inst - (pos % 6);
        // println!("{}", (offset + 11) % 6 + 1);
        pos += (offset + 11) % 6 + 1;
    }
    pos
}
