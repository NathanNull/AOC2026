use crate::helpers::parse::*;

enum Operation {
    Add(i64),
    SubFrom(i64),
}

impl Operation {
    fn run(&self, val: i64) -> i64 {
        match self {
            Self::Add(n) => val + n,
            Self::SubFrom(n) => n - val,
        }
    }

    fn reverse(&self, (min, max): (i64, i64)) -> (i64, i64) {
        match self {
            Self::Add(n) => (min.saturating_sub(*n), max.saturating_sub(*n)),
            Self::SubFrom(n) => (n.saturating_sub(max), n.saturating_sub(min)),
        }
    }
}

enum Condition {
    Greater(i64),
    Less(i64),
    Always,
}

impl Condition {
    fn matches(&self, val: i64) -> bool {
        match self {
            Self::Always => true,
            Self::Greater(n) => val > *n,
            Self::Less(n) => val < *n,
        }
    }

    fn match_range(&self) -> (i64, i64) {
        match self {
            Self::Always => (i64::MIN, i64::MAX),
            Self::Greater(n) => (n + 1, i64::MAX),
            Self::Less(n) => (i64::MIN, n - 1),
        }
    }

    fn skip_range(&self) -> Option<(i64, i64)> {
        match self {
            Self::Always => None,
            Self::Greater(n) => Some((i64::MIN, *n)),
            Self::Less(n) => Some((*n, i64::MAX)),
        }
    }
}

struct Instruction(Operation, Condition);

impl Instruction {
    fn eval(&self, val: i64) -> i64 {
        if self.1.matches(val) {
            self.0.run(val)
        } else {
            val
        }
    }

    fn reverse(&self, after: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
        fn intersect((min1, max1): (i64, i64), (min2, max2): (i64, i64)) -> Option<(i64, i64)> {
            let min = min1.max(min2);
            let max = max1.min(max2);
            (min <= max).then_some((min, max))
        }

        let mut before = vec![];

        for range in after {
            let bf_op = self.0.reverse(range);

            let match_r = self.1.match_range();
            let skip_r = self.1.skip_range();

            if let Some(r) = intersect(match_r, bf_op) {
                before.push(r);
            }

            if let Some(r) = skip_r.and_then(|sr| intersect(sr, range)) {
                before.push(r);
            }
        }

        before
    }
}

pub fn main(input: String, #[allow(unused_variables)] pt1: bool) {
    let line = p_regex("acc = ")
        >> ((p_regex("acc") >> p_regex(" \\+ ") >> p_n::<i64>()).map(Operation::Add)
            | (p_n::<i64>() << p_regex(" \\- ") << p_regex("acc")).map(Operation::SubFrom))
        & (p_regex(" if acc ") >> p_bool('>', ['<']) << p_oneof([' ']) & p_n::<i64>())
            .maybe()
            .map(|c| match c {
                None => Condition::Always,
                Some((true, n)) => Condition::Greater(n),
                Some((false, n)) => Condition::Less(n),
            });
    let parser = line.map(|(a, b)| Instruction(a, b)).sep_by(p_newline(), ..);
    let instrs = parser.parse_full(&input).unwrap();

    if pt1 {
        let mut acc = 2026;
        for instr in instrs {
            acc = instr.eval(acc);
        }
        println!("Final val: {acc}");
    } else {
        // 128266496858668 is too low, wtf
        println!("Vals(1): {}", get_ids_rev(&instrs, vec![(2026, 2026)]));
        // println!(
        //     "Vals: {}",
        //     get_ids_rev(&instrs, 2026, &mut HashMap::new()).len()
        // )
    }
}

fn get_ids_rev(ops: &[Instruction], ranges: Vec<(i64, i64)>) -> usize {
    println!("Left: {}, Ranges: {}", ops.len(), ranges.len());

    let instr = match ops.last() {
        Some(l) => l,
        None => return ranges.iter().map(|(min, max)| max - min + 1).sum::<i64>() as usize,
    };

    let before = instr.reverse(ranges);

    get_ids_rev(&ops[0..ops.len() - 1], merge(before))
}

fn merge(mut ranges: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    ranges.sort_by_key(|r| r.0);

    let mut merged: Vec<(i64, i64)> = vec![];

    for range in ranges {
        if let Some(r) = merged.last_mut()
            && range.0 <= r.1 + 1
        {
            let new_end = r.1.max(range.1);
            *r = (r.0, new_end);
        } else {
            merged.push(range);
        }
    }

    merged
}
