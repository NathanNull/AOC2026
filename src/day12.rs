use std::collections::HashMap;

use itertools::Itertools;

use crate::helpers::{
    grid::{Grid, Point},
    parse::*,
    search::{GraphNode, floodstra},
};

pub fn main(input: String, #[allow(unused_variables)] pt1: bool) {
    let parser = (p_regex("Room \"") >> char::is_alphanumeric.into()
        << p_regex("\":")
        << p_newline()
        << p_newline()
        & Grid::parse(char::is_alphanumeric.into()) << p_newline() << p_newline()
        & Grid::parse(p_bool('.', ['#'])))
    .sep_by(p_newline() & p_newline() & p_newline(), ..)
    .map(|v| HashMap::<_, _>::from_iter(v.into_iter().map(|(name, rec, mun)| (name, (rec, mun)))));
    let rooms = parser.parse_full(&input).unwrap();

    // println!(
    //     "T: {:?}",
    //     pathfind_base(&rooms.get(&'T').unwrap().1)
    //         .into_iter()
    //         .format("\n")
    // );

    let paths = pathfind_rec(&rooms, 'T', 8, &mut HashMap::new());
    let mut min_dist = usize::MAX;
    let rsize = rooms.get(&'T').unwrap().0.size();
    for (start, targets) in paths {
        if start.iter().any(|Point(x, _)| *x != 0) {
            continue;
        }
        for (end, dist) in targets {
            if end.iter().any(|Point(x, _)| *x != rsize.0 - 1) {
                continue;
            }
            if dist < min_dist {
                min_dist = dist;
            }
        }
    }
    println!("Min dist: {min_dist}");
}

type PathMap = HashMap<Vec<Point>, HashMap<Vec<Point>, usize>>;
fn pathfind_base(room: &Grid<bool>) -> PathMap {
    let mut paths = HashMap::new();
    for (point, &pass) in room.points() {
        if !pass
            || (![0, room.size().0 - 1].contains(&point.0)
                && ![0, room.size().1 - 1].contains(&point.1))
        {
            continue;
        }

        let mut ppaths = HashMap::new();
        for (end, (_, dist)) in room.floodstra(point, |p, _| p.is_some_and(|p| *p)) {
            if ![0, room.size().0 - 1].contains(&end.0) && ![0, room.size().1 - 1].contains(&end.1)
            {
                continue;
            }
            if end == point {
                continue;
            }
            ppaths.insert(vec![end], dist);
        }
        paths.insert(vec![point], ppaths);
    }
    paths
}

fn pathfind_rec(
    rooms: &HashMap<char, (Grid<char>, Grid<bool>)>,
    base: char,
    depth: usize,
    cache: &mut HashMap<(char, usize), PathMap>,
) -> PathMap {
    if let Some(cached) = cache.get(&(base, depth)) {
        return cached.clone();
    }

    if depth == 0 {
        let b = pathfind_base(&rooms.get(&base).unwrap().1);
        cache.insert((base, depth), b.clone());
        return b;
    }

    let rec = &rooms.get(&base).unwrap().0;
    // println!("{rec}");
    // println!("{:?}", rec.size());
    let room = Grid::from_size_fill(Point::origin(), rec.size() - Point(1, 1), |p| {
        pathfind_rec(rooms, *rec.get(p).unwrap(), depth - 1, cache)
    });

    let mut paths = HashMap::new();
    let rs = room.size();
    for (point, inner_paths) in room.points() {
        if ![0, room.size().0 - 1].contains(&point.0) && ![0, room.size().1 - 1].contains(&point.1)
        {
            continue;
        }
        for ip in inner_paths.keys() {
            if (ip.iter().all(|p| p.0 == 0) && point.0 == 0)
                || (ip.iter().all(|p| p.1 == 0) && point.0 == 0)
                || (ip.iter().all(|p| p.0 == rs.0 - 1) && point.0 == rs.0 - 1)
                || (ip.iter().all(|p| p.1 == rs.1 - 1) && point.1 == rs.1 - 1)
            {
                let mut ppaths = HashMap::new();
                // println!("Flooding {point:?} : {ip:?} in {base}");
                let searched = floodstra(
                    |(cell, off)| {
                        println!("{cell:?}, {off:?}");
                        let cell_paths = room.get(cell).unwrap();
                        println!("{cell_paths:?}");
                        let mut neighbours = vec![];
                        for (target, dist) in cell_paths.get(&off).unwrap() {
                            if !target.iter().all(|p| p.0 == 0)
                                && !target.iter().all(|p| p.1 == 0)
                                && !target.iter().all(|p| p.0 == rs.0 - 1)
                                && !target.iter().all(|p| p.1 == rs.1 - 1)
                            {
                                continue;
                            }
                            neighbours.push(((cell, target.clone()), *dist));
                        }
                        if off.iter().all(|p| p.0 == 0) && cell.0 > 0 {
                            neighbours.push((
                                (
                                    cell + Point(-1, 0),
                                    off.iter().map(|p| Point(rs.0 - 1, p.1)).collect(),
                                ),
                                1,
                            ));
                        }
                        if off.iter().all(|p| p.1 == 0) && cell.1 > 0 {
                            neighbours.push((
                                (
                                    cell + Point(0, -1),
                                    off.iter().map(|p| Point(p.0, rs.1 - 1)).collect(),
                                ),
                                1,
                            ));
                        }
                        if off.iter().all(|p| p.0 == rs.0 - 1) && cell.0 < rs.0 - 1 {
                            neighbours.push((
                                (
                                    cell + Point(1, 0),
                                    off.iter().map(|p| Point(0, p.1)).collect(),
                                ),
                                1,
                            ));
                        }
                        if off.iter().all(|p| p.1 == rs.1 - 1) && cell.1 < rs.1 - 1 {
                            neighbours.push((
                                (
                                    cell + Point(0, 1),
                                    off.iter().map(|p| Point(p.0, 0)).collect(),
                                ),
                                1,
                            ));
                        }
                        println!("-> {neighbours:?}\n\n");
                        neighbours
                    },
                    (point, ip.clone()),
                );
                for ((tc, tip), (_, dist)) in searched {
                    ppaths.insert([tc].into_iter().chain(tip.clone()).collect(), dist);
                }
                paths.insert([point].into_iter().chain(ip.clone()).collect(), ppaths);
            }
        }
    }
    cache.insert((base, depth), paths.clone());
    paths
}

impl GraphNode for (Point, Vec<Point>) {}
