use crate::helpers::range::Range;
use itertools::Itertools;
use std::{
    ops::{BitAnd, BitOr, Mul, Shl, Shr},
    str::FromStr,
};

// TODO: fix this garbage

trait ParserFn<'out, Out: 'out>: Fn(&str) -> Option<(Out, &str)> {
    fn box_clone(&self) -> Box<dyn ParserFn<'out, Out> + 'out>;
}
impl<'out, Out: 'out, T: Fn(&str) -> Option<(Out, &str)> + Clone + 'out> ParserFn<'out, Out> for T {
    fn box_clone(&self) -> Box<dyn ParserFn<'out, Out> + 'out> {
        Box::new(self.clone())
    }
}

pub struct Parser<'out, Out: 'out>(Box<dyn ParserFn<'out, Out> + 'out>);

impl<'out, Out: 'out> Clone for Parser<'out, Out> {
    fn clone(&self) -> Self {
        Self(self.0.box_clone())
    }
}

impl<'out, Out> Parser<'out, Out> {
    pub fn parse<'a>(&self, input: &'a str) -> Option<(Out, &'a str)> {
        (self.0)(input)
    }
    pub fn parse_full(&self, input: &str) -> Option<Out> {
        let (out, res) = self.parse(input)?;
        if res.is_empty() { Some(out) } else { None }
    }
    pub fn try_map<'t, T: 't>(self, func: impl Fn(Out) -> Option<T> + Clone + 't) -> Parser<'t, T>
    where
        'out: 't,
    {
        Parser(Box::new(move |input| {
            let (out, res) = self.parse(input)?;
            Some(((func)(out)?, res))
        }))
    }
    pub fn map<'t, T: 't>(self, func: impl Fn(Out) -> T + Clone + 't) -> Parser<'t, T>
    where
        'out: 't,
    {
        self.try_map(move |out| Some((func)(out)))
    }
    pub fn sep_by<Sep: 'out>(
        self,
        sep: Parser<'out, Sep>,
        range: impl Into<Range>,
    ) -> Parser<'out, Vec<Out>> {
        let range = range.into();
        (self.clone() & ((sep >> self) * range.shift(-1))).map(move |(first, mut rest)| {
            rest.insert(0, first);
            rest
        })
    }

    pub fn matches<'t, T: Clone + 't>(self, tests: Vec<(Out, T)>, fail: T) -> Parser<'t, T>
    where
        Out: PartialEq + Clone,
        'out: 't,
    {
        self.map(move |out| {
            if let Some((_, success)) = tests.iter().find(|(o, _)| *o == out) {
                success.clone()
            } else {
                fail.clone()
            }
        })
    }
}

impl<'o, O1: 'o, O2: 'o> BitAnd<Parser<'o, O2>> for Parser<'o, O1> {
    type Output = Parser<'o, (O1, O2)>;

    fn bitand(self, rhs: Parser<'o, O2>) -> Self::Output {
        Parser(Box::new(move |input| {
            self.parse(input)
                .and_then(|(o1, res)| Some((o1, rhs.parse(res)?)))
                .map(|(o1, (o2, res))| ((o1, o2), res))
        }))
    }
}

impl<'o, Out: 'o> BitOr<Parser<'o, Out>> for Parser<'o, Out> {
    type Output = Parser<'o, Out>;

    fn bitor(self, rhs: Parser<'o, Out>) -> Self::Output {
        Parser(Box::new(move |input| {
            self.parse(input).or_else(|| rhs.parse(input))
        }))
    }
}

impl<'o, O1: 'o, O2: 'o> Shr<Parser<'o, O2>> for Parser<'o, O1> {
    type Output = Parser<'o, O2>;

    fn shr(self, rhs: Parser<'o, O2>) -> Self::Output {
        #[allow(clippy::suspicious_arithmetic_impl)] // Yes, really, this is supposed to be bit_and
        (self & rhs).map(|(_, o2)| o2)
    }
}

impl<'o, O1: 'o, O2: 'o> Shl<Parser<'o, O2>> for Parser<'o, O1> {
    type Output = Parser<'o, O1>;

    fn shl(self, rhs: Parser<'o, O2>) -> Self::Output {
        #[allow(clippy::suspicious_arithmetic_impl)] // Yes, really, this is supposed to be bit_and
        (self & rhs).map(|(o1, _)| o1)
    }
}

impl<'o, Out: 'o, R: Into<Range>> Mul<R> for Parser<'o, Out> {
    type Output = Parser<'o, Vec<Out>>;

    fn mul(self, rhs: R) -> Self::Output {
        let range = rhs.into();
        Parser(Box::new(move |mut input| {
            let mut res = vec![];
            while res.len() <= range.max() {
                if let Some((out, rem)) = self.parse(input) {
                    input = rem;
                    res.push(out);
                } else {
                    break;
                }
            }
            if range.contains(res.len()) {
                Some((res, input))
            } else {
                None
            }
        }))
    }
}

impl<'f, F: Fn(char) -> bool + Clone + 'f> From<F> for Parser<'f, char> {
    fn from(pred: F) -> Self {
        Parser(Box::new(move |input| {
            let c = input.chars().next()?;
            if (pred)(c) {
                Some((c, &input[1..]))
            } else {
                None
            }
        }))
    }
}

impl From<char> for Parser<'static, char> {
    fn from(c: char) -> Self {
        (move |test| test == c).into()
    }
}

impl From<()> for Parser<'static, ()> {
    fn from(_: ()) -> Self {
        Parser(Box::new(|input| Some(((), input))))
    }
}

#[macro_export]
macro_rules! p {
    ($v: expr) => {
        Parser::from($v)
    };
}

pub fn p_oneof(c: impl IntoIterator<Item = char>) -> Parser<'static, char> {
    let chars = c.into_iter().collect::<Vec<_>>();
    (move |c| chars.contains(&c)).into()
}

pub fn p_string(s: impl Into<String>) -> Parser<'static, String> {
    s.into()
        .chars()
        .map(|c| p!(c).map(|c| c.to_string()))
        .reduce(|acc, p| (acc & p).map(|(s1, s2)| s1 + &s2))
        .unwrap_or(p!(()).map(|_| String::new()))
}

pub fn p_alnum() -> Parser<'static, String> {
    (p!(|c: char| c.is_alphanumeric()) * (1..)).map(|r| r.iter().join(""))
}

pub fn p_newline() -> Parser<'static, char> {
    (p!('\r') * (0..=1)) >> p!('\n')
}

pub fn p_n<'a, Int: FromStr + 'a>() -> Parser<'a, Int> {
    ((p!('-') * (0..=1)) & (p!(|c: char| c.is_ascii_digit()) * ..))
        .try_map(|(sign, chars)| sign.into_iter().chain(chars).join("").parse::<Int>().ok())
}
