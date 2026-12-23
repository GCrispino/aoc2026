use std::collections::HashSet;

use crate::utils::types::Point;

pub struct Rectangle {
    pub points: [Point; 4],
}

impl Rectangle {
    pub fn new(points: [Point; 4]) -> Self {
        Rectangle { points }
    }

    pub fn rotate(self: &Self, factor: i32) -> Rectangle {
        let points = [
            (self.points[0].0, self.points[0].1 + factor),
            (self.points[1].0 + factor, self.points[1].1),
            (self.points[2].0, self.points[2].1 - factor),
            (self.points[3].0 - factor, self.points[3].1),
        ];
        Rectangle { points }
    }
}

impl From<&Square> for Rectangle {
    fn from(value: &Square) -> Self {
        let point = value.point;
        let size = value.size as i32;
        let points = [
            point,
            (point.0, point.1 + size - 1),
            (point.0 + size - 1, point.1 + size - 1),
            (point.0 + size - 1, point.1),
        ];
        Rectangle { points }
    }
}

impl From<Square> for Rectangle {
    fn from(value: Square) -> Self {
        (&value).into()
    }
}

pub struct Square {
    pub point: Point,
    pub size: usize,
}

impl Default for Square {
    fn default() -> Self {
        Square {
            point: (0, 0),
            size: 0,
        }
    }
}

impl Square {
    pub fn new(point: Point, size: usize) -> Square {
        Square {
            point,
            size,
        }
    }
}

pub fn check_rectangle(map: &HashSet<Point>, rect: &Rectangle) -> bool {
    let n = map.len() as i32;

    let points = rect.points;
    if points.len() == 1 {
        return false;
    }
    // println!("  {:?}", points);
    let points_inside: Vec<&Point> = points.iter().filter(|(i, j)| *i < n && *j < n).collect();
    if points_inside.len() <= 1 {
        return false;
    }
    points_inside
        .iter()
        .all(|(i, j)| map.contains(&(*i, *j)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derive_points() {
        let s = Square::new((0, 0), 5);

        let rect: Rectangle = (&s).into();

        assert_eq!(rect.points, [(0, 0), (0, 4), (4, 4), (4, 0)]);
    }

    #[test]
    fn rotates_square() {
        let s = Square::new((0, 0), 5);

        let rect: Rectangle = (&s).into();
        let rect2 = rect.rotate(1);

        assert_eq!(rect2.points, [(0, 1), (1, 4), (4, 3), (3, 0)]);
    }
}
