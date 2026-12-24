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
            Point(self.points[0].0, self.points[0].1 + factor),
            Point(self.points[1].0 + factor, self.points[1].1),
            Point(self.points[2].0, self.points[2].1 - factor),
            Point(self.points[3].0 - factor, self.points[3].1),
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
            Point(point.0, point.1 + size - 1),
            Point(point.0 + size - 1, point.1 + size - 1),
            Point(point.0 + size - 1, point.1),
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
            point: Point(0, 0),
            size: 0,
        }
    }
}

impl Square {
    pub fn new(point: Point, size: usize) -> Square {
        Square { point, size }
    }
}

pub fn check_rectangle(map: &HashSet<Point>, rect: &Rectangle) -> bool {
    let n = map.len() as i32;

    let points = rect.points;
    if points.len() == 1 {
        return false;
    }
    // println!("  {:?}", points);
    let points_inside: Vec<&Point> = points
        .iter()
        .filter(|Point(i, j)| *i < n && *j < n)
        .collect();
    if points_inside.len() <= 1 {
        return false;
    }
    points_inside
        .iter()
        .all(|Point(i, j)| map.contains(&Point(*i, *j)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derive_points() {
        let s = Square::new(Point(0, 0), 5);

        let rect: Rectangle = (&s).into();

        assert_eq!(
            rect.points,
            [Point(0, 0), Point(0, 4), Point(4, 4), Point(4, 0)]
        );
    }

    #[test]
    fn rotates_square() {
        let s = Square::new(Point(0, 0), 5);

        let rect: Rectangle = (&s).into();
        let rect2 = rect.rotate(1);

        assert_eq!(
            rect2.points,
            [Point(0, 1), Point(1, 4), Point(4, 3), Point(3, 0)]
        );
    }
}
