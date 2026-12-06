use std::{collections::HashMap, error::Error};

pub enum SortOrder {
    Decreasing,
    Increasing
}

pub fn solve(item_ids: Vec<String>, order: SortOrder) -> Result<i32, Box<dyn Error>> {
    let counter: HashMap<String, i32> = item_ids.iter().fold(HashMap::new(), |mut m, id| {
        let entry = m.entry(id.clone());
        let val = entry.or_insert(0);
        *val += 1;

        m
    });

    let mut counts: Vec<_> = counter.iter().collect();

    counts.sort_by_key(|(_, b)| match order {
        SortOrder::Increasing => **b,
        SortOrder::Decreasing => -**b,
    });

    let ans: i32 = counts[0..3]
        .iter()
        .map(|(a, _)| (**a).parse::<i32>().expect("should be a number"))
        .product();

    Ok(ans)
}
