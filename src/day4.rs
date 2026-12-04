use itertools::Itertools;

use crate::helpers::parse::*;

pub fn main(input: String, #[allow(unused_variables)] pt1: bool) {
    let parser = (p_oneof("roygbv?".chars()).map(|c| if c == '?' { None } else { Some(c) }) * ..)
        .sep_by(p_newline(), ..);
    let input = parser.parse_full(&input).unwrap();
    if pt1 {
        let mut sum = 0;
        for barcode in input {
            sum += find_inst_len(barcode);
        }
        println!("Sum: {sum}");
    } else {
        let full_pat = input.into_iter().flatten().collect_vec();
        println!("Full barcode instruction length: {}", find_inst_len(full_pat));
    }
}

fn find_inst_len(code: Vec<Option<char>>) -> usize {
    'len: for pat_len in 1..code.len() {
        let mut pat = vec![None; pat_len];
        for (idx, letter) in code.iter().enumerate() {
            let pos = idx % pat_len;
            if let Some(l) = letter {
                if let Some(pl) = pat[pos]
                    && pl != *l
                {
                    continue 'len;
                } else {
                    pat[pos] = Some(*l);
                }
            }
        }
        // println!("code {code:?} gives {pat_len}");
        return pat_len;
    }

    // A full-length instruction set is always valid (as a fallback)
    code.len()
}
