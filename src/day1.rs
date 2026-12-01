use std::collections::HashMap;

use itertools::Itertools;

use crate::helpers::parse::{self, p_newline};

pub fn main(input: String, #[allow(unused_variables)] pt1: bool) {
    let parser = parse::p_n::<i32>().sep_by(p_newline(), 1..);
    let ipt = parser.parse_full(&input).unwrap();
    let mut freqs: HashMap<i32, usize> = HashMap::new();
    for val in ipt {
        *freqs.entry(val).or_default() += 1;
    }
    let mut freqs_arr = freqs.into_iter().collect_vec();
    freqs_arr.sort_by_key(|(_,b)|if pt1 {usize::MAX - *b} else {*b});
    println!("{}", freqs_arr[0].0 * freqs_arr[1].0 * freqs_arr[2].0);
}
