use std::{collections::HashSet, error::Error};

use crate::{
    days::day5::common::{apply_buttons, search, Button},
    utils,
};

pub fn solve() -> Result<(), Box<dyn Error>> {
    let input = utils::read_from_file_to_string("day5/input/real.txt".to_string())?;

    let spl: Vec<&str> = input.split(" ").collect();
    let btns: Vec<Button> = spl
        .iter()
        .map(|s| (*s).try_into())
        .collect::<Result<Vec<_>, _>>()?;

    let visited = search(&btns, None);
    // println!("{:?}", visited);
    let mut res_set: HashSet<u64> = HashSet::new();
    for btns in visited {
        let res = apply_buttons(0, &btns);
        res_set.insert(res as u64);
        // println!("  btns: {:?}, res: {}", btns, res,)
    }

    let ans: u64 = res_set.iter().sum();
    println!("{}", ans);

    Ok(())
}
