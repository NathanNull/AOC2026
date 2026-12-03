use num_traits::Num;
use std::{
    fmt::Display,
    hash::Hash,
    ops::{Add, AddAssign, Div, Mul},
};

#[allow(dead_code)]
pub fn lcm(nums: &[i64]) -> i64 {
    if nums.len() == 1 {
        return nums[0];
    }
    let a = nums[0];
    let b = lcm(&nums[1..]);
    a * b / gcd(a, b)
}

#[allow(dead_code)]
pub fn gcd<N: Num + Clone>(a: N, b: N) -> N {
    if b.is_zero() {
        return a;
    }
    gcd(b.clone(), a % b)
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[allow(clippy::derive_ord_xor_partial_ord)]
pub struct OrderedFloat(pub f64);
impl Eq for OrderedFloat {}
impl Ord for OrderedFloat {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0
            .partial_cmp(&other.0)
            .expect("There's probably a NaN or something idk lmao")
    }
}
impl Hash for OrderedFloat {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.to_bits().hash(state);
    }
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub struct Fraction(u128, u128);

impl Fraction {
    pub fn new(num: u128, den: u128) -> Self {
        let gcd = gcd(num, den);
        Self(num / gcd, den / gcd)
    }
    pub fn ceil(&self) -> Self {
        Self::new(self.0.div_ceil(self.1), 1)
    }
    pub fn floor(&self) -> Self {
        Self::new(self.0.div(self.1), 1)
    }
    pub fn num(&self) -> u128 {
        self.0
    }
    pub fn den(&self) -> u128 {
        self.1
    }
}

impl Div for Fraction {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        Self::new(self.0 * rhs.1, self.1 * rhs.0)
    }
}

impl Mul<usize> for Fraction {
    type Output = Self;

    fn mul(self, rhs: usize) -> Self::Output {
        Self::new(self.0 * rhs as u128, self.1)
    }
}

impl Add for Fraction {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.0 * rhs.1 + self.1 * rhs.0, self.1 * rhs.1)
    }
}

impl AddAssign for Fraction {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Display for Fraction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}", self.0, self.1)
    }
}
