use std::collections::HashMap;

use itertools::Itertools;

use crate::helpers::{
    grid::{Direction as Dir, Grid, GridDisplay, MaybePOI, Point},
    parse::*,
    search::{GraphNode, a_star, dijkstra, floodstra},
};

#[derive(PartialEq)]
enum Tile {
    Wall,
    Path,
}

#[derive(PartialEq)]
enum POI {
    Robot,
    Shelter,
}

struct ParseTile(char);
impl MaybePOI for ParseTile {
    type Inner = Tile;

    type POI = POI;

    fn destruct(self) -> (Self::Inner, Option<Self::POI>) {
        match self.0 {
            '#' => (Tile::Wall, None),
            '.' => (Tile::Path, None),
            '@' => (Tile::Path, Some(POI::Robot)),
            'S' => (Tile::Path, Some(POI::Shelter)),
            _ => unreachable!("invalid char"),
        }
    }
}

pub fn main(input: String, #[allow(unused_variables)] pt1: bool) {
    let parser = Grid::parse(p_oneof(['#', '.', '@', 'S']).map(ParseTile))
        .sep_by(p_newline() & p_newline(), ..);
    let grids = parser.parse_full(&input).unwrap();

    let mut res = 1;
    for grid in grids {
        let (grid, pois) = grid.get_pois();
        let robots = pois
            .iter()
            .filter(|(_, p)| *p == POI::Robot)
            .map(|(p, _)| *p)
            .collect_vec();

        let goals = pois
            .iter()
            .filter(|(_, p)| *p == POI::Shelter)
            .map(|(p, _)| *p)
            .collect_vec();

        let steps = if pt1 {
            do_grid_pt1(grid, robots, goals)
        } else {
            do_grid_pt2(grid, robots, goals)
        };
        println!("{steps} steps");
        res *= steps;
    }

    println!("Instruction Product: {res}");
}

fn do_grid_pt1(grid: Grid<Tile>, robots: Vec<Point>, goals: Vec<Point>) -> usize {
    let mut steps = 0;
    for robot in robots {
        for goal in &goals {
            if let Some((_, len)) = grid.a_star(robot, *goal, |tile, _| tile == Some(&Tile::Path)) {
                steps += len;
                break;
            }
        }
    }
    steps
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
struct RobotPosns(Vec<Point>);

impl GraphNode for RobotPosns {}

fn do_grid_pt2(grid: Grid<Tile>, robots: Vec<Point>, goals: Vec<Point>) -> usize {
    let path_caches: HashMap<Point, usize> = HashMap::from_iter(
        goals
            .iter()
            .flat_map(|g| grid.floodstra(*g, |t, _| t == Some(&Tile::Path)))
            .map(|(p, (_, d))| (p, d)),
    );

    let res = a_star::<RobotPosns, usize>(
        |posns| {
            Dir::iter()
                .into_iter()
                .map(|d| {
                    (
                        RobotPosns(
                            posns
                                .0
                                .iter()
                                .map(|p| {
                                    if grid.get(*p + d.offset()) == Some(&Tile::Path) {
                                        *p + d.offset()
                                    } else {
                                        *p
                                    }
                                })
                                .collect_vec(),
                        ),
                        1,
                    )
                })
                .collect_vec()
        },
        RobotPosns(robots),
        (&|ps: &RobotPosns| ps.0.iter().all(|p| goals.contains(p))) as &dyn Fn(&RobotPosns) -> bool,
        |ps| {
            ps.0.iter()
                .map(|p| *path_caches.get(p).unwrap())
                .max()
                .unwrap()
        },
    );
    // println!("{res:?}");
    if let Some((_, b)) = res {
        b
    } else {
        unreachable!("Path should exist")
    }
}
