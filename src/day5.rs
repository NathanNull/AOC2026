use crate::helpers::parse::*;
use std::collections::HashMap;

enum Op {
    Digit(usize),
    Mul(usize),
    Div(usize),
    Conv(char, char),
    Oct,
    Bksp,
}

impl Op {
    fn operate(&self, val: usize) -> usize {
        let tret = match self {
            Op::Digit(d) => val * 10 + d,
            Op::Mul(m) => val * m,
            Op::Div(d) => val / d,
            Op::Conv(a, b) => val.to_string().replace(*a, &b.to_string()).parse().unwrap(),
            Op::Oct => format!("{val:o}").parse().unwrap(),
            Op::Bksp => val / 10,
        };
        if tret > 9999 { val } else { tret }
    }
}

pub fn main(input: String, #[allow(unused_variables)] pt1: bool) {
    let conv = (Parser::from(|_| true) << '-'.into() << '>'.into() & Parser::from(|_| true))
        .map(|(a, b)| Op::Conv(a, b));
    let inner = conv
        | p_n::<usize>().map(Op::Digit)
        | (Parser::from('*') >> p_n::<usize>().map(Op::Mul))
        | (Parser::from('/') >> p_n::<usize>().map(Op::Div))
        | p_regex("oct").map(|_| Op::Oct)
        | p_regex("bksp").map(|_| Op::Bksp);
    let p_inner = Parser::from('[') >> inner << ']'.into();
    let parser = p_inner.sep_by(' '.into(), ..);

    let ops = parser.parse_full(&input).unwrap();
    let mut ires = HashMap::new();
    reachable_iter(0, &ops, if pt1 { Some(3) } else { None }, &mut ires);
    println!("Sum of reached numbers: {}", ires.keys().sum::<usize>());
}

fn reachable_iter(
    val: usize,
    ops: &[Op],
    presses: Option<usize>,
    reach_set: &mut HashMap<usize, Option<usize>>,
) {
    reach_set.insert(val, presses);
    if presses == Some(0) {
        return;
    }
    for op in ops {
        let new_val = op.operate(val);
        if reach_set
            .get(&new_val)
            .and_then(|p| *p)
            .is_none_or(|p| presses.is_some_and(|cpr| cpr > p))
        {
            reachable_iter(new_val, ops, presses.map(|p| p - 1), reach_set);
        }
    }
}
