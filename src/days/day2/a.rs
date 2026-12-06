use std::error::Error;

use crate::utils;

pub fn execute_program(program: String) -> u32 {
    let waypoint_pattern: Vec<char> = "roygbv".chars().collect();
    let n_waypoints = waypoint_pattern.len();

    let program_chars: Vec<char> = program.chars().collect();

    let mut distance_traveled = 0u32;

    let mut i_waypoint = 1u32;
    let mut i_program = 0u32;
    let mut origin = 0u32;
    let mut i = 1;
    while i_program < program.len() as u32 {
        let next_color = program_chars[i_program as usize];
        let waypoint = waypoint_pattern[i_waypoint as usize];
        // println!("  i = {}, i_program = {}, i_waypoint = {}, waypoint = {}, next_color = {}", i, i_program, i_waypoint, waypoint, next_color);
        if next_color == waypoint {
            distance_traveled += i - origin;
            origin = i;
            i_program += 1;
        }

        i_waypoint = (i_waypoint + 1) % (n_waypoints as u32);
        i += 1;
    }

    distance_traveled
}

pub fn solve() -> Result<(), Box<dyn Error>> {
    let program = utils::read_from_file_to_string("day2/input/real.txt".to_string())?;
    // let program = "obbvb".to_string();
    // let program = "roygbv".to_string();
    // let program = "vvvvvv".to_string();
    // let program = "vbgyor".to_string();

    let ans = execute_program(program.clone());

    // println!("{:?}", program);
    println!("{:?}", ans);

    Ok(())
}
