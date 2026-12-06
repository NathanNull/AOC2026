use std::collections::{HashMap, HashSet};

use crate::helpers::{
    grid::{Grid, GridDisplay, Point},
    parse::*,
};

pub fn main(input: String, #[allow(unused_variables)] pt1: bool) {
    let parser = (p_n::<usize>() << p_oneof(['-'])
        & (p_n::<usize>())
            .sep_by(p_oneof([',']), 1..)
            .map(HashSet::from_iter))
    .sep_by(p_newline(), ..);
    let mut graph: HashMap<usize, HashSet<usize>> =
        HashMap::from_iter(parser.parse_full(&input).unwrap());
    for (light, conns) in graph.clone() {
        for cl in conns {
            graph.entry(cl).or_default().insert(light);
        }
    }

    let gs = graph.len().isqrt() as i64;
    let mut grid = Grid::from_size_fill(Point::origin(), Point(gs - 1, gs - 1), |_| 0);
    let (&topleft, _) = graph.iter().find(|(_, cs)| cs.len() == 2).unwrap();
    grid.insert(Point::origin(), topleft);

    let mut inserted: HashMap<usize, Point> = HashMap::from_iter([(topleft, Point(0, 0))]);
    for i in 1..gs * 2 - 1 {
        let x_vals = if i < gs {
            (1..=i).chain([0])
        } else {
            (i - gs + 2..=gs - 1).chain([i - gs + 1])
        };
        for x in x_vals {
            let y = i - x;
            let n = if x == i {
                Point(x - 1, 0)
            } else {
                Point(x, y - 1)
            };

            let m = if x == 0 {
                Point(x, y - 1)
            } else {
                Point(x - 1, y)
            };

            for &p_neighbour in graph.get(grid.get(n).unwrap()).unwrap() {
                if !inserted.contains_key(&p_neighbour)
                    && graph
                        .get(grid.get(m).unwrap())
                        .unwrap()
                        .contains(&p_neighbour)
                {
                    grid.insert(Point(x, y), p_neighbour);
                    inserted.insert(p_neighbour, Point(x, y));

                    break;
                }
            }
        }
    }

    if pt1 {
        println!("{}", grid.get(Point(gs / 2, gs / 2)).unwrap());
    } else {
        // Actual coords in grid
        let mut p1r = *inserted.get(&1).unwrap();
        let p2r = *inserted.get(&2).unwrap();
        // Don't even need point 3, since I'm assuming the transformation is flips+shift
        // let p3r = *inserted.get(&3).unwrap();

        // Hardcoded coords from problem spec
        let p1 = Point(47, 30);
        let p2 = Point(29, 59);
        // let p3 = Point(56, 35);

        // Figure out flips from p1-2
        let p12d = p1 - p2;
        let p12dr = p1r - p2r;
        let switch_coords = p12d.x().abs() != p12dr.x().abs();
        let x_neg = p12d.x() != if switch_coords { p12dr.y() } else { p12dr.x() };
        let y_neg = p12d.y() != if switch_coords { p12dr.x() } else { p12dr.y() };

        // Get the 2026 point and transform it (and 1) according to the flips
        let mut p26r = *inserted.get(&2026).unwrap();
        if switch_coords {
            p1r = Point(p1r.1, p1r.0);
            p26r = Point(p26r.1, p26r.0);
        }
        if x_neg {
            p1r.0 *= -1;
            p26r.0 *= -1;
        }
        if y_neg {
            p1r.1 *= -1;
            p26r.1 *= -1;
        }

        // Then find any necessary offset and apply it.
        let offset = p1 - p1r;
        println!("offset: {offset:?}");
        println!("final coords: {:?}", p26r + offset);
    }
}

impl GridDisplay for usize {
    fn to_char(&self) -> char {
        self.to_string().chars().next().unwrap()
    }
}
