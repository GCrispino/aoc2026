use std::error::Error;

use crate::utils;

type Point = (u32, u32);

struct Square {
    point: Point,
    size: usize,
}

impl Square {
    fn derive_points(self: &Self) -> [Point; 4] {
        let point = self.point;
        let size = self.size as u32;
        [
            point,
            (point.0, point.1 + size - 1),
            (point.0 + size - 1, point.1),
            (point.0 + size - 1, point.1 + size - 1),
        ]
    }
}

fn check_square(map: &Vec<Vec<char>>, s: &Square) -> bool {
    let n = map.len() as u32;

    let points = &s.derive_points();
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
        // .map(|(i, j)| {
        //     println!("  {:?}", (i, j));
        //     (i, j)
        // })
        .all(|(i, j)| map[*i as usize][*j as usize] == '#')
}

pub fn find_squares(map: &Vec<Vec<char>>) -> u32 {
    let n = map.len();

    let mut n_squares = 0u32;
    for i in 0..n - 1 {
        for j in 0..n - 1 {
            let p: Point = (i as u32, j as u32);
            // println!("  {:?}", (i, j));
            for k in 2..n + 1 {
                if i + k > n || j + k > n {
                    continue;
                }
                let sq = Square { point: p, size: k };
                if check_square(map, &sq) {
                    n_squares += 1;
                    // println!("  {:?}", (i, j));
                    // println!("    {}", k);
                }
            }
        }
    }

    n_squares
}

pub fn solve() -> Result<(), Box<dyn Error>> {
    let lines = utils::read_from_file_to_string_list("day3/input/real.txt".to_string())?;

    let map: Vec<Vec<char>> = lines.iter().map(|line| line.chars().collect()).collect();

    // utils::print_matrix(&map);

    let ans = find_squares(&map);

    println!("{}", ans);
    Ok(())
}
