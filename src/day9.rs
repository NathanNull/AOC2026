use std::collections::HashMap;

use itertools::Itertools;

use crate::helpers::{
    grid::{Direction as Dir, Grid, GridDisplay, Point},
    parse::*,
    search::dijkstra,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tile {
    Block,
    Vert,
    Hori,
    LD,
    RD,
    RU,
    LU,
}

impl Tile {
    fn outputs_to(&self, dir: Dir) -> bool {
        match self {
            Tile::Block => vec![],
            Tile::Vert => vec![Dir::Up, Dir::Down],
            Tile::Hori => vec![Dir::Left, Dir::Right],
            Tile::LD => vec![Dir::Left, Dir::Down],
            Tile::RD => vec![Dir::Down, Dir::Right],
            Tile::RU => vec![Dir::Up, Dir::Right],
            Tile::LU => vec![Dir::Left, Dir::Up],
        }
        .contains(&dir)
    }

    fn print_time(&self) -> usize {
        match self {
            Tile::Block => 0,
            Tile::Vert => 2,
            Tile::Hori => 3,
            Tile::LD => 7,
            Tile::RD => 5,
            Tile::RU => 11,
            Tile::LU => 13,
        }
    }

    const fn iter() -> [Self; 6] {
        [
            // Self::Block,
            Self::Vert,
            Self::Hori,
            Self::LD,
            Self::RD,
            Self::RU,
            Self::LU,
        ]
    }
}

pub fn main(input: String, #[allow(unused_variables)] pt1: bool) {
    let parser = Grid::parse(
        p_oneof(['.', '#', '|', '-', 'F', '7', 'L', 'J']).map(|c| match c {
            '.' => None,
            '#' => Some(Tile::Block),
            '|' => Some(Tile::Vert),
            '-' => Some(Tile::Hori),
            'F' => Some(Tile::RD),
            '7' => Some(Tile::LD),
            'L' => Some(Tile::RU),
            'J' => Some(Tile::LU),
            _ => unreachable!(),
        }),
    );

    let mut grid = parser.parse_full(&input).unwrap();

    println!("Initial populate");
    let mut neighbours_known = HashMap::new();
    let mut to_explore = vec![];
    for (p, c) in grid.points() {
        let mut n_decided = 0;
        for dir in Dir::iter() {
            let offset = dir.offset();
            if grid.get(p + offset).is_none_or(|p| p.is_some()) {
                n_decided += 1;
            }
        }
        // println!("{p:?}: {n_decided}");
        neighbours_known.insert(p, n_decided);
        if n_decided >= 2 && c.is_none() {
            to_explore.push(p);
        }
    }
    populate_board(&mut grid, to_explore, true);

    if pt1 {
        // println!("{grid}");

        println!("Time: {}", time_board(&grid));
        return;
    }

    while let Some(none_p) = { grid.points().find(|(_, p)| p.is_none()).map(|(p, _)| p) } {
        let mut target_pos = none_p;
        let mut last_dir = None;
        // println!("{grid}");
        println!(
            "Tiles remaining: {}",
            grid.points().filter(|(_, p)| p.is_none()).count()
        );
        loop {
            println!("Target is {target_pos:?}");
            let f = fits(&grid, target_pos, false).collect_vec();
            for option in f {
                println!("Guessing {target_pos:?} as {option:?}");
                grid.insert(target_pos, Some(option));
                if populate_board(
                    &mut grid,
                    Dir::iter().map(|d| target_pos + d.offset()).to_vec(),
                    false,
                ) {
                    let exit_dir = Dir::iter()
                        .iter()
                        .find(|d| {
                            option.outputs_to(**d)
                                && last_dir.is_none_or(|l: Dir| l != d.opposite())
                        })
                        .copied()
                        .unwrap();
                    target_pos += exit_dir.offset();
                    last_dir = Some(exit_dir);
                    break;
                }
            }
            if grid.get(target_pos).is_none_or(|g| g.is_some()) {
                break;
            }
        }
    }

    // println!("{grid}");
    println!("Time: {}", time_board(&grid));
}

fn time_board(grid: &Grid<Option<Tile>>) -> usize {
    let mut time = 0;
    for (Point(x, y), tile) in grid.points() {
        if let Some(tile) = tile {
            // println!("{tile:?} at {x},{y}");
            let pos_factor = 1 + (1000 * x) + y;
            // println!("{}, {}", tile.print_time(), pos_factor as usize);
            time += tile.print_time() * (pos_factor as usize);
        }
    }
    time
}

fn fits(
    grid: &Grid<Option<Tile>>,
    point: Point,
    ignore_partition: bool,
) -> impl Iterator<Item = Tile> {
    let mut outputs = [None; 4];
    for (i, dir) in Dir::iter().iter().enumerate() {
        let neighbour = point + dir.offset();
        match grid.get(neighbour) {
            None => outputs[i] = Some(false),
            Some(Some(t)) => outputs[i] = Some(t.outputs_to(dir.opposite())),
            Some(None) => (),
        }
    }

    Tile::iter().into_iter().filter(move |t| {
        Dir::iter().into_iter().enumerate().all(|(i, d)| {
            if let Some(o) = outputs[i] {
                t.outputs_to(d) == o
            } else {
                true
            }
        }) && (ignore_partition || {
            Dir::iter()
                .into_iter()
                .enumerate()
                .filter(|(i, d)| outputs[*i].is_none() && !t.outputs_to(*d))
                .map(|(_, d)| point + d.offset())
                .all(|target| detect_partition(grid, point, *t, target))
        })
    })
}

fn populate_board(
    grid: &mut Grid<Option<Tile>>,
    mut to_explore: Vec<Point>,
    ignore_partition: bool,
) -> bool {
    let mut added = vec![];
    while let Some(p) = to_explore.pop() {
        if grid.get(p).is_none_or(|t| t.is_some()) {
            continue;
        }

        // println!("Checking {p:?}");

        // println!("Outputs: {outputs:?}");

        let possible = fits(grid, p, ignore_partition).collect_vec();

        // println!("Possible: {possible:?}");

        if let Some(t) = possible.first().copied() {
            if possible.get(1).is_none() {
                grid.insert(p, Some(t));
                added.push(p);
                to_explore.extend(Dir::iter().map(|d| p + d.offset()));
            }
        } else {
            for a in added {
                grid.insert(a, None);
            }
            return false;
        }
    }

    true
}

fn detect_partition(grid: &Grid<Option<Tile>>, start: Point, stile: Tile, target: Point) -> bool {
    dijkstra(
        |pt| {
            let tile = if pt == start {
                Some(stile)
            } else if let Some(t) = grid.get(pt) {
                *t
            } else {
                return vec![];
            };
            let mut outputs = vec![];
            for dir in match tile {
                None => Dir::iter().to_vec(),
                Some(t) => Dir::iter()
                    .into_iter()
                    .filter(|d| t.outputs_to(*d))
                    .collect_vec(),
            } {
                let p = pt + dir.offset();
                if let Some(t) = grid.get(p)
                    && match t {
                        None => true,
                        Some(t) => t.outputs_to(dir.opposite()),
                    }
                {
                    outputs.push((p, 1usize));
                }
            }
            outputs
        },
        start,
        target,
    )
    .is_some()
}

impl GridDisplay for Option<Tile> {
    fn to_char(&self) -> char {
        match self {
            None => '.',
            Some(Tile::Block) => '#',
            Some(Tile::Vert) => '|',
            Some(Tile::Hori) => '-',
            Some(Tile::LD) => '7',
            Some(Tile::RD) => 'F',
            Some(Tile::RU) => 'L',
            Some(Tile::LU) => 'J',
        }
    }
}
