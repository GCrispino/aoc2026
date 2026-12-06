use std::{error::Error, println};

use crate::{days::day1::common, utils};

pub fn solve() -> Result<(), Box<dyn Error>> {
    let item_ids = utils::read_from_file_to_string_list("day1/input/real.txt".to_string())?;

    let ans = common::solve(item_ids, common::SortOrder::Decreasing)?;

    println!("{:?}", ans);

    Ok(())
}
