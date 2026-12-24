use std::{collections::HashSet, error::Error};

use crate::{
    days::day3::common::{check_rectangle, Rectangle, Square},
    utils::{self, types::Point},
};

pub fn find_squares(map: &HashSet<Point>, n: usize) -> u32 {
    let mut n_squares = 0u32;
    for i in 0..n - 1 {
        for j in 0..n - 1 {
            let p = Point(i as i32, j as i32);
            // println!("  {:?}", (i, j));
            for k in 2..n + 1 {
                if i + k > n || j + k > n {
                    continue;
                }
                let sq = Square::new(p, k);
                for rotation_factor in 0..k - 1 {
                    let sq_rect: Rectangle = (&sq).into();
                    let rotated_square_rect = sq_rect.rotate(rotation_factor as i32);
                    if check_rectangle(map, &rotated_square_rect.into()) {
                        n_squares += 1;
                        // println!("  {:?}", (i, j));
                        // println!("    {}", k);
                    }
                }
            }
        }
    }

    n_squares
}

pub fn solve() -> Result<(), Box<dyn Error>> {
    let lines = utils::read_from_file_to_string_list("day3/input/real.txt".to_string())?;

    let mut map: HashSet<Point> = HashSet::new();
    lines.iter().enumerate().for_each(|(i, line)| {
        line.chars().enumerate().for_each(|(j, c)| {
            if c == '#' {
                map.insert(Point(i as i32, j as i32));
            }
        });
    });

    let n = lines.len();
    let ans = find_squares(&map, n);

    println!("{}", ans);

    Ok(())
}
