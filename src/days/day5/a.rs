use std::{
    collections::{HashSet, VecDeque},
    error::Error,
};

use crate::{
    days::day5::common::{apply_buttons, Button},
    utils,
};

type State<'a> = Vec<&'a Button>;

fn search<'a>(buttons: &'a [Button], h: u32) -> HashSet<State<'a>> {
    let mut visited: HashSet<State> = HashSet::new();

    let mut to_visit: VecDeque<State> = VecDeque::from_iter(buttons.iter().map(|btn| vec![btn]));

    while !to_visit.is_empty() {
        let btns = to_visit.pop_front().unwrap();
        visited.insert(btns.clone());
        let n_btns = btns.len();

        if n_btns as u32 == h {
            continue;
        }

        for btn in buttons {
            let mut new_btns = btns.clone();
            new_btns.push(btn);

            if !visited.contains(&new_btns) {
                to_visit.push_back(new_btns);
            }
        }
    }

    visited
}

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

    let visited = search(&btns, 3);
    // println!("{:?}", visited);
    let mut res_set: HashSet<u32> = HashSet::new();
    for btns in visited {
        let res = apply_buttons(0, &btns);
        res_set.insert(res);
        // println!("  btns: {:?}, res: {}", btns, res,)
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
