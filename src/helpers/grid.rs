#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
#[allow(dead_code)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}
use Direction as D;

#[allow(dead_code)]
impl Direction {
    pub fn from_char(c: char) -> Self {
        match c {
            'U' => D::Up,
            'D' => D::Down,
            'L' => D::Left,
            'R' => D::Right,
            _ => panic!("Invalid direction"),
        }
    }

    pub fn offset(&self) -> (i64, i64) {
        match self {
            D::Up => (0, -1),
            D::Down => (0, 1),
            D::Right => (1, 0),
            D::Left => (-1, 0),
        }
    }

    pub fn opposite(&self) -> Self {
        match self {
            D::Up => D::Down,
            D::Down => D::Up,
            D::Right => D::Left,
            D::Left => D::Right,
        }
    }

    pub fn iter() -> [Self; 4] {
        [D::Up, D::Down, D::Left, D::Right]
    }
}

// Intersect red-red connection (horizontal) with line (vertical)
pub fn intersect_perp((x1, x2, yp): (i64, i64, i64), (y1, y2, xp): (i64, i64, i64)) -> bool {
    let x_hit = (x1 - xp).signum() != (x2 - xp).signum();
    let y_hit = (y1 - yp).signum() != (y2 - yp).signum();
    x_hit && y_hit
}