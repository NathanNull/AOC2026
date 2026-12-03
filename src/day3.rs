use std::collections::{HashSet};

use crate::helpers::{
    grid::{Grid, Point},
    parse::*,
};

pub fn main(input: String, #[allow(unused_variables)] pt1: bool) {
    let parser = Grid::parse(p_bool('#', ['.']));
    let grid = parser.parse_full(&input).unwrap();

    let trees: HashSet<Point> = HashSet::from_iter(grid.points_where(|t|*t).map(|(p,_)|p));

    let mut squares_duped = 0;
    for &t1 in &trees {
        for &t2 in &trees {
            let offset = t2 - t1;
            // This filtering works perfectly if we're in pt1
            if (pt1 && (offset.y() != 0 || offset.x() < 0)) || offset == Point::origin() {
                continue;
            }
            let t3 = t1 + offset.rotate_cw();
            let t4 = t2 + offset.rotate_cw();
            if trees.contains(&t3) && trees.contains(&t4) {
                squares_duped += 1;
            }
        }
    }

    // In pt2 we overcount by a factor of 4 (since every corner of a square [t1] works with its counterclockwise one [t2])
    println!("squares: {}", if pt1 {squares_duped} else {squares_duped / 4});
}
