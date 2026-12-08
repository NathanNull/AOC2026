pub mod grid;
pub mod math;
pub mod matrix;
pub mod parse;
pub mod range;
pub mod search;
mod tuple;

#[allow(dead_code)]
pub fn first_n<const N: usize, T: Default + Copy>(iter: &mut impl Iterator<Item = T>) -> [T; N] {
    let mut ret: [T; N] = [T::default(); N];
    for idx in ret.iter_mut().take(N) {
        *idx = iter.next().unwrap();
    }
    ret
}

pub fn get_reference(base: &str, referenced: String) -> Option<&str> {
    let idx = base.find(&referenced)?;
    Some(&base[idx..idx + referenced.len()])
}
