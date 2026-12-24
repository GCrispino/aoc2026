use regex::{Captures, Regex};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    error::Error,
    sync::LazyLock,
};

use crate::utils::{self, types::Point};

static RE_LOC_INPUT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?<loc_name>\w+) is (?<loc_spec>.*)$")
        .expect("general input regex should be valid")
});
static RE_LOC_SPECIFIED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^at (?<coord_1>[0-9]+),(?<coord_2>[0-9]+)$")
        .expect("specified location regex should be valid")
});
static RE_LOC_DEPENDENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?<coord_1>[+-][0-9]+),(?<coord_2>[+-][0-9]+) from (?<src_loc>\w+)$")
        .expect("dependent location regex should be valid")
});
static RE_LOC_BETWEEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^between (?<loc_1>\w+) and (?<loc_2>\w+)$")
        .expect("'between' location regex should be valid")
});

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Location {
    Specified(Specified),
    Dependent(Dependent),
    Between(Between),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Specified {
    name: String,
    point: Point,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Dependent {
    name: String,
    point: Point,
    dependent_location_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Between {
    name: String,
    dependent_location_name1: String,
    dependent_location_name2: String,
}

impl Location {
    fn name(self: &Self) -> String {
        match self {
            Location::Specified(specified) => specified.name.clone(),
            Location::Dependent(dependent) => dependent.name.clone(),
            Location::Between(between) => between.name.clone(),
        }
    }

    fn dependents(self: &Self) -> Vec<&str> {
        match self {
            Location::Specified(_) => vec![],
            Location::Dependent(dependent) => vec![&dependent.dependent_location_name],
            Location::Between(between) => vec![
                &between.dependent_location_name1,
                &between.dependent_location_name2,
            ],
        }
    }

    fn compute_from_deps(self: &Self, deps: &HashMap<String, Point>) -> Result<Point, String> {
        match self {
            Location::Specified(_) => Err("specified location can't compute from deps".into()),
            Location::Dependent(Dependent {
                dependent_location_name,
                name: _,
                point,
            }) => Ok(*point + *deps.get(dependent_location_name).unwrap()),
            Location::Between(Between {
                name: _,
                dependent_location_name1,
                dependent_location_name2,
            }) => {
                let sum_deps = *deps.get(dependent_location_name1).unwrap()
                    + *deps.get(dependent_location_name2).unwrap();
                Ok(Point(sum_deps.0 / 2, sum_deps.1 / 2))
            }
        }
    }
}

impl TryFrom<String> for Location {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        // println!("  Location::try_from string: {}", value);
        let err_fn = |value: &str| Err(format!("{} is not a valid Location string input", value));
        let general_caps = match RE_LOC_INPUT.captures(&value) {
            Some(general_caps) => general_caps,
            None => return err_fn(&value),
        };

        let loc_name_match = general_caps
            .name("loc_name")
            .ok_or("didn't match location name in Location string input")?;
        let loc_spec_match = general_caps
            .name("loc_spec")
            .ok_or("didn't match valid location spec in Location string input")?;

        let loc_name = loc_name_match.as_str();
        let loc_spec = loc_spec_match.as_str();
        // println!("    loc_name: {}, loc_spec: {}", loc_name, loc_spec);

        let match_coords_from_capture = |caps: &Captures| -> Result<Point, String> {
            let coord_1_match = caps
                .name("coord_1")
                .ok_or("didn't match location's first coordination in Location string input")?;
            let coord_2_match = caps
                .name("coord_2")
                .ok_or("didn't match location's second coordination in Location string input")?;

            let coord1 = coord_1_match
                .as_str()
                .parse::<i32>()
                .map_err(|x| x.to_string())?;
            let coord2 = coord_2_match
                .as_str()
                .parse::<i32>()
                .map_err(|x| x.to_string())?;

            Ok(Point(coord1, coord2))
        };

        if let Some(specified_caps) = RE_LOC_SPECIFIED.captures(loc_spec) {
            return Ok(Location::Specified(Specified {
                name: loc_name.to_string(),
                point: match_coords_from_capture(&specified_caps)?,
            }));
        }

        if let Some(dependent_caps) = RE_LOC_DEPENDENT.captures(loc_spec) {
            let point = match_coords_from_capture(&dependent_caps)?;

            let source_location_match = dependent_caps
                .name("src_loc")
                .ok_or("didn't match location's source location in Location string input")?;

            return Ok(Location::Dependent(Dependent {
                name: loc_name.to_string(),
                point,
                dependent_location_name: source_location_match.as_str().to_string(),
            }));
        }

        if let Some(between_caps) = RE_LOC_BETWEEN.captures(loc_spec) {
            let loc1_match = between_caps.name("loc_1").ok_or(
                "didn't match location's first location in 'between' Location string input",
            )?;
            let loc2_match = between_caps.name("loc_2").ok_or(
                "didn't match location's first location in 'between' Location string input",
            )?;

            return Ok(Location::Between(Between {
                name: loc_name.to_string(),
                dependent_location_name1: loc1_match.as_str().to_string(),
                dependent_location_name2: loc2_match.as_str().to_string(),
            }));
        }

        Err("invalid location string format".to_owned())
    }
}

impl TryFrom<&str> for Location {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Location::try_from(value.to_string())
    }
}

fn read_input() -> Result<Vec<Location>, Box<dyn Error>> {
    let lines = utils::read_from_file_to_string_list("day7/input/real.txt".to_string())?;

    let locs_result: Result<Vec<Location>, String> = lines
        .iter()
        .map(|line| Location::try_from(line.to_string()))
        .collect();
    let locs = locs_result?;

    // for loc in &locs {
    //     println!("{:?}", loc);
    // }
    Ok(locs)
}

fn compute_shovel_location(locs: &[Location]) -> Result<Point, String> {
    let mut computed_locs: HashMap<String, Point> = HashMap::new();
    let locs_map: HashMap<String, &Location> =
        HashMap::from_iter(locs.iter().map(|loc| (loc.clone().name(), loc)));
    let mut stack: VecDeque<_> = locs.iter().map(|loc| loc.clone().name()).collect();

    while !stack.is_empty() {
        let last = stack.back().expect("stack shouldn't be empty").clone();
        let mut last_is_computed = computed_locs.contains_key(&last.to_string());
        // println!("  stack: {:?}", stack);
        // println!("    computed_locs: {:?}", computed_locs);
        // println!("    last: {:?}, is computed: {}", last, last_is_computed);
        // let mut buffer = String::new();
        // let stdin = io::stdin();
        // stdin.read_line(&mut buffer).unwrap();
        let loc = locs_map
            .get(&last)
            .expect(&format!("location {} should exist", last));

        if let Location::Specified(specified) = loc {
            computed_locs.insert(last.clone(), specified.point);
            last_is_computed = true;
        }
        let deps = loc.dependents();
        let mut solved = true;

        for d in deps {
            if !computed_locs.contains_key(d) {
                stack.push_back(d.to_string());
                solved = false;
            }
        }
        if solved {
            stack.pop_back();
            if !last_is_computed {
                let computed_location: Point = loc.compute_from_deps(&computed_locs)?;
                computed_locs.insert(last.clone(), computed_location);
            }
            // if last == "SHOVEL" {
            //     let x = computed_locs.get("SHOVEL").map(|x| x.clone());
            //     return x.clone().ok_or("error ".to_string());
            // }
        }
    }

    let x = computed_locs.get("SHOVEL").map(|x| x.clone());
    x.clone().ok_or("error ".to_string())
}

fn reachable_from_shovel(locs: &[Location]) -> Result<HashSet<String>, String> {
    let locs_map: HashMap<String, &Location> =
        HashMap::from_iter(locs.iter().map(|loc| (loc.clone().name(), loc)));

    let mut stack: VecDeque<String> = VecDeque::new();
    stack.push_back("SHOVEL".to_string());

    let mut visited: HashSet<String> = HashSet::new();

    while !stack.is_empty() {
        let popped = stack.pop_back().unwrap();

        let loc = locs_map.get(&popped).unwrap();
        visited.insert(popped);

        let deps = loc.dependents();
        for d in deps {
            if !visited.contains(d) {
                stack.push_back(d.to_string());
            }
        }
    }

    Ok(visited)
}

pub fn solve() -> Result<(), Box<dyn Error>> {
    let locs = read_input()?;
    let reachable = reachable_from_shovel(&locs)?;
    // println!("REACHABLE: {:?}", reachable);
    let reachable_locs: Vec<Location> = locs
        .iter()
        .filter(|loc| {
            let name = loc.name();
            reachable.contains(&name)
        })
        .map(|l| l.clone())
        .collect();

    let res = compute_shovel_location(&reachable_locs).unwrap();

    println!("{},{}", res.0, res.1);

    Ok(())
}
