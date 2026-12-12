use crate::helpers::{
    math::gcd,
    parse::{Parser, p_newline, p_oneof},
    search::{GraphNode, a_star, dijkstra, floodfill, floodstra},
};
use std::{
    collections::HashMap,
    fmt::Display,
    ops::{Add, AddAssign, Div, Mul, Sub},
};

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash, PartialOrd, Ord)]
pub struct Point(pub i64, pub i64);

impl GraphNode for Point {}

impl Point {
    pub fn origin() -> Self {
        Self(0, 0)
    }
    pub fn manhattan_magnitude(&self) -> u64 {
        (self.0.abs() + self.1.abs()) as u64
    }
    pub fn reduce(&self) -> Point {
        let gcd = gcd(self.0, self.1).abs();
        Point(self.0 / gcd, self.1 / gcd)
    }
    /// Computes the reference angle of a line from (0,0) to the point
    /// May be non-deterministic
    pub fn angle(&self) -> f64 {
        f64::atan2(-self.1 as f64, self.0 as f64)
    }
    pub fn rotate_cw(self) -> Self {
        Self(-self.1, self.0)
    }
    pub fn length(&self) -> f64 {
        ((self.0 * self.0 + self.1 * self.1) as f64).sqrt()
    }
    pub fn x(&self) -> i64 {
        self.0
    }
    pub fn y(&self) -> i64 {
        self.1
    }
}

impl Add for Point {
    type Output = Point;

    fn add(self, rhs: Self) -> Self::Output {
        Point(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl Sub for Point {
    type Output = Point;

    fn sub(self, rhs: Self) -> Self::Output {
        Point(self.0 - rhs.0, self.1 - rhs.1)
    }
}

impl Mul<i64> for Point {
    type Output = Point;

    fn mul(self, rhs: i64) -> Self::Output {
        Point(self.0 * rhs, self.1 * rhs)
    }
}

impl Div<i64> for Point {
    type Output = Point;

    fn div(self, rhs: i64) -> Self::Output {
        Point(self.0 / rhs, self.1 / rhs)
    }
}

impl AddAssign for Point {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
        self.1 += rhs.1;
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub enum AxisLine {
    Horizontal { left: i64, right: i64, y: i64 },
    Vertical { top: i64, bottom: i64, x: i64 },
}

impl AxisLine {
    pub fn new(p1: Point, p2: Point) -> Option<Self> {
        match (p1.0 == p2.0, p1.1 == p2.1) {
            (true, true) => None, // TODO: degenerate lines?
            (true, false) => Some(Self::Vertical {
                top: p1.1.min(p2.1),
                bottom: p1.1.max(p2.1),
                x: p1.0,
            }),
            (false, true) => Some(Self::Horizontal {
                left: p1.0.min(p2.0),
                right: p1.0.max(p2.0),
                y: p1.1,
            }),
            (false, false) => None,
        }
    }

    pub fn from_point_dir(point: Point, dir: Direction, amt: i64) -> Self {
        let end = point + (dir.offset() * amt);
        Self::new(point, end)
            .expect("This should always be valid, since directions can only change one axis")
    }

    pub fn intersection(&self, other: &Self) -> Vec<Point> {
        match (self, other) {
            (
                AxisLine::Horizontal {
                    left: min1,
                    right: max1,
                    y: const1,
                },
                AxisLine::Horizontal {
                    left: min2,
                    right: max2,
                    y: const2,
                },
            )
            | (
                AxisLine::Vertical {
                    top: min1,
                    bottom: max1,
                    x: const1,
                },
                AxisLine::Vertical {
                    top: min2,
                    bottom: max2,
                    x: const2,
                },
            ) => {
                if const1 != const2 {
                    return vec![];
                }
                let lowest = min1.max(min2);
                let highest = max1.min(max2);
                if highest < lowest {
                    vec![]
                } else {
                    (*lowest..=*highest)
                        .map(|v| match self {
                            Self::Horizontal {
                                left: _,
                                right: _,
                                y: _,
                            } => Point(v, *const1),
                            Self::Vertical {
                                top: _,
                                bottom: _,
                                x: _,
                            } => Point(*const1, v),
                        })
                        .collect()
                }
            }
            (AxisLine::Horizontal { left, right, y }, AxisLine::Vertical { top, bottom, x })
            | (AxisLine::Vertical { top, bottom, x }, AxisLine::Horizontal { left, right, y }) => {
                if !(*left..=*right).contains(x) || !(*top..=*bottom).contains(y) {
                    vec![]
                } else {
                    vec![Point(*x, *y)]
                }
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
#[allow(dead_code)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

use Direction as D;
use itertools::Itertools;

#[allow(dead_code)]
impl Direction {
    pub const fn from_char(c: char) -> Self {
        match c {
            'U' => D::Up,
            'D' => D::Down,
            'L' => D::Left,
            'R' => D::Right,
            _ => panic!("Invalid direction"),
        }
    }

    pub const fn offset(&self) -> Point {
        match self {
            D::Up => Point(0, -1),
            D::Down => Point(0, 1),
            D::Right => Point(1, 0),
            D::Left => Point(-1, 0),
        }
    }

    pub const fn from_offset(offset: Point) -> Self {
        match offset {
            Point(0, -1) => D::Up,
            Point(0, 1) => D::Down,
            Point(1, 0) => D::Right,
            Point(-1, 0) => D::Left,
            _ => panic!("Invalid offset"),
        }
    }

    pub const fn opposite(&self) -> Self {
        match self {
            D::Up => D::Down,
            D::Down => D::Up,
            D::Right => D::Left,
            D::Left => D::Right,
        }
    }

    pub const fn iter() -> [Self; 4] {
        [D::Up, D::Down, D::Left, D::Right]
    }

    pub const fn rotate_cw(&self) -> Self {
        match self {
            D::Up => D::Right,
            D::Down => D::Left,
            D::Left => D::Up,
            D::Right => D::Down,
        }
    }

    pub const fn rotate_ccw(&self) -> Self {
        self.rotate_cw().opposite()
    }

    pub fn parse() -> Parser<Self> {
        p_oneof("LRUD".chars())
            .matches(vec![('U', D::Up), ('L', D::Left), ('D', D::Down)], D::Right)
    }
}

#[derive(Clone)]
pub struct Grid<T> {
    top_left: Point,
    entries: Vec<Vec<T>>,
}

pub trait MaybePOI {
    type Inner;
    type POI;
    fn destruct(self) -> (Self::Inner, Option<Self::POI>);
}

impl<Inner, POI> MaybePOI for (Inner, Option<POI>) {
    type Inner = Inner;
    type POI = POI;

    fn destruct(self) -> (Self::Inner, Option<Self::POI>) {
        self
    }
}

type POIVec<P> = Vec<(Point, P)>;

impl<T> Grid<T> {
    pub fn top_left(&self) -> Point {
        self.top_left
    }

    pub fn get(&self, point: Point) -> Option<&T> {
        let offset = point - self.top_left;
        self.entries
            .get(usize::try_from(offset.y()).ok()?)?
            .get(usize::try_from(offset.x()).ok()?)
    }

    pub fn get_mut(&mut self, point: Point) -> Option<&mut T> {
        let offset = point - self.top_left;
        self.entries
            .get_mut(usize::try_from(offset.y()).ok()?)?
            .get_mut(usize::try_from(offset.x()).ok()?)
    }

    pub fn insert(&mut self, point: Point, ele: T) -> Option<()> {
        let Point(x, y) = point + self.top_left;
        if x < 0 || y < 0 {
            return None;
        }
        *self.entries.get_mut(y as usize)?.get_mut(x as usize)? = ele;
        Some(())
    }

    pub fn parse(ele: Parser<T>) -> Parser<Grid<T>> {
        (ele * (1..)).sep_by(p_newline(), 1..).map(|entries| Self {
            top_left: Point::origin(),
            entries,
        })
    }

    pub fn expand(self, ele: T) -> Self
    where
        T: Clone,
    {
        let wall = (0..self.size().0 + 2).map(|_| ele.clone()).collect_vec();
        Self {
            top_left: self.top_left,
            entries: [wall.clone()]
                .into_iter()
                .chain(self.entries.into_iter().map(|r| {
                    [ele.clone()]
                        .into_iter()
                        .chain(r)
                        .chain([ele.clone()])
                        .collect_vec()
                }))
                .chain([wall])
                .collect_vec(),
        }
    }

    pub fn get_pois(self) -> (Grid<T::Inner>, POIVec<T::POI>)
    where
        T: MaybePOI,
    {
        let mut pois = vec![];
        let entries = self
            .entries
            .into_iter()
            .enumerate()
            .map(|(y, row)| {
                row.into_iter()
                    .enumerate()
                    .map(|(x, ele)| {
                        let (inner, o_poi) = ele.destruct();
                        if let Some(poi) = o_poi {
                            pois.push((Point(x as i64, y as i64) + self.top_left, poi))
                        }
                        inner
                    })
                    .collect()
            })
            .collect();
        (
            Grid {
                entries,
                top_left: self.top_left,
            },
            pois,
        )
    }

    pub fn points(&self) -> impl Iterator<Item = (Point, &T)> {
        self.entries.iter().enumerate().flat_map(move |(y, row)| {
            row.iter()
                .enumerate()
                .map(move |(x, entry)| (Point(x as i64, y as i64) + self.top_left, entry))
        })
    }

    pub fn neighbours(&self, point: Point) -> impl Iterator<Item = Point> {
        Direction::iter()
            .map(|d| point + d.offset()).into_iter()
            .filter(|p| self.get(*p).is_some())
    }

    pub fn points_mut(&mut self) -> impl Iterator<Item = (Point, &mut T)> {
        let tl = self.top_left;
        self.entries
            .iter_mut()
            .enumerate()
            .flat_map(move |(y, row)| {
                row.iter_mut()
                    .enumerate()
                    .map(move |(x, entry)| (Point(x as i64, y as i64) + tl, entry))
            })
    }

    pub fn points_where<F: Fn(&T) -> bool + Clone + 'static>(
        &self,
        predicate: F,
    ) -> impl Iterator<Item = (Point, &T)> {
        self.entries.iter().enumerate().flat_map(move |(y, row)| {
            let p = predicate.clone();
            row.iter().enumerate().filter_map(move |(x, entry)| {
                if (p)(entry) {
                    Some((Point(x as i64, y as i64) + self.top_left, entry))
                } else {
                    None
                }
            })
        })
    }

    pub fn from_size_fill<F: FnMut(Point) -> T>(
        mut top_left: Point,
        mut bottom_right: Point,
        mut fill: F,
    ) -> Self {
        // Ensure the top right and bottom left are actually in their respective orientations
        (top_left.0, bottom_right.0) = (
            top_left.0.min(bottom_right.0),
            top_left.0.max(bottom_right.0),
        );
        (top_left.1, bottom_right.1) = (
            top_left.1.min(bottom_right.1),
            top_left.1.max(bottom_right.1),
        );
        let mut entries = vec![];
        for y in top_left.y()..=bottom_right.y() {
            let mut row = vec![];
            for x in top_left.x()..=bottom_right.x() {
                row.push((fill)(Point(x, y)))
            }
            entries.push(row);
        }
        Self { entries, top_left }
    }

    pub fn from_map(map: &HashMap<Point, T>, default: T) -> Self
    where
        T: Clone,
    {
        let min_x = map.keys().map(|p| p.x()).min().unwrap_or_default();
        let max_x = map.keys().map(|p| p.x()).max().unwrap_or_default();
        let min_y = map.keys().map(|p| p.y()).min().unwrap_or_default();
        let max_y = map.keys().map(|p| p.y()).max().unwrap_or_default();
        Self::from_size_fill(Point(min_x, min_y), Point(max_x, max_y), |p| {
            map.get(&p).unwrap_or(&default).clone()
        })
    }

    pub fn stringify<F: Fn(&T) -> char>(&self, map: F) -> String {
        let mut res = String::with_capacity(
            self.entries.len() * (self.entries.first().map(|r| r.len()).unwrap_or(0) + 1),
        );
        for row in &self.entries {
            for entry in row {
                res += &(map)(entry).to_string();
            }
            res += "\n";
        }
        res
    }

    pub fn size(&self) -> Point {
        Point(
            self.entries.first().map(|r| r.len()).unwrap_or_default() as i64,
            self.entries.len() as i64,
        )
    }

    pub fn dijkstra<'a>(
        &'a self,
        start: Point,
        end: Point,
        is_open: impl Fn(Option<&'a T>) -> bool,
    ) -> Option<(Vec<Point>, usize)> {
        dijkstra(
            |n| {
                Direction::iter()
                    .into_iter()
                    .filter_map(|d| {
                        let new_pos = n + d.offset();
                        if (is_open)(self.get(new_pos)) {
                            Some((new_pos, 1))
                        } else {
                            None
                        }
                    })
                    .collect()
            },
            start,
            end,
        )
    }

    fn search_neighbours<'a>(
        &'a self,
        n: Point,
        is_open: &impl Fn(Option<&'a T>, Point) -> bool,
    ) -> Vec<(Point, usize)> {
        Direction::iter()
            .into_iter()
            .filter_map(|d| {
                let new_pos = n + d.offset();
                if (is_open)(self.get(new_pos), new_pos) {
                    Some((new_pos, 1))
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn a_star<'a>(
        &'a self,
        start: Point,
        end: Point,
        is_open: impl Fn(Option<&'a T>, Point) -> bool,
    ) -> Option<(Vec<Point>, usize)> {
        a_star(
            |n| self.search_neighbours(n, &is_open),
            start,
            end,
            |p| (*p - end).manhattan_magnitude() as usize,
        )
    }

    pub fn floodfill<'a>(
        &'a self,
        start: Point,
        is_open: impl Fn(Option<&'a T>, Point) -> bool,
        is_edge: impl Fn(Option<&'a T>, Point) -> bool,
    ) -> HashMap<Point, usize> {
        floodfill(
            |n| {
                if (is_edge)(self.get(n), n) {
                    return vec![];
                }
                self.search_neighbours(n, &is_open)
            },
            start,
        )
    }

    pub fn floodstra<'a>(
        &'a self,
        end: Point,
        is_open: impl Fn(Option<&'a T>, Point) -> bool,
    ) -> HashMap<Point, (Option<Point>, usize)> {
        floodstra(|n| self.search_neighbours(n, &is_open), end)
    }
}

pub trait GridDisplay {
    fn to_char(&self) -> char;
}

impl<T: GridDisplay> Display for Grid<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.stringify(T::to_char))
    }
}

impl GridDisplay for char {
    fn to_char(&self) -> char {
        *self
    }
}
