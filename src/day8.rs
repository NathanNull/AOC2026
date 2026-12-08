use itertools::Itertools;

use crate::helpers::parse::*;

pub fn main(input: String, #[allow(unused_variables)] pt1: bool) {
    // println!("{}", get_char_at("abcde", 5));
    // println!("{}", get_char_at("abcde", 6));
    // println!("{}", get_char_at("abcde", 7));

    // return;

    let parser = p_regex("Seed: ") >> p_alnum() << p_newline() << p_regex("Password start: ")
        & p_n::<usize>() << p_newline() << p_regex("Password length: ")
        & p_n::<usize>();
    let (seed, start, length) = parser.parse_full(&input).unwrap();
    let start = if pt1 {start} else {start + 100000000000000};
    let pwd = (start - 1..start + length - 1)
        .map(|i| get_char_at(&seed, i))
        .join("");
    // let mut copy_start = 0;
    // while seed.len() < start + length {
    //     let copy_end = copy_start * 2;
    //     for i in (copy_start..=copy_end).rev() {
    //         seed.push(seed[i]);
    //     }
    //     copy_start += 1;
    // }

    // println!("{}", seed.iter().join(""));

    println!("Password is {}", pwd)
}

// n(n+1)/2 <= p
// n^2

fn get_char_at(seed: &str, pos: usize) -> char {
    if pos < seed.len() {
        return seed.chars().nth(pos).unwrap();
    }
    let copy_start = (((1. + 8. * (pos - seed.len()) as f64).sqrt() - 1.) / 2.).floor() as usize;
    // println!("{copy_start}");
    let copy_end = copy_start * 2;
    let triangle_below = (copy_start) * (copy_start + 1) / 2 + seed.len();
    // println!("t {triangle_below}");
    let offset = pos - triangle_below;
    let copied_pos = copy_end - offset;
    // println!("copied: {copied_pos}");
    get_char_at(seed, copied_pos)
}
