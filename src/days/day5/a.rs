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

    // println!("{}", input);
    // println!("{:?}", spl);
    // println!("{:?}", btns);

    let visited = search(&btns, Some(3));
    // println!("{:?}", visited);
    let mut res_set: HashSet<u32> = HashSet::new();
    for btns in visited {
        let res = apply_buttons(0, &btns);
        res_set.insert(res);
        println!("  btns: {:?}, res: {}", btns, res,)
    }

    let ans: u32 = res_set.iter().sum();
    println!("{}", ans);

    //
    // let mut res_sorted: Vec<&u32> = res_set.iter().collect();
    // res_sorted.sort();
    // for res in res_sorted {
    //     println!("  res: {}", res,)
    // }

    Ok(())
}
