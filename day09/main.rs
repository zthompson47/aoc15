use std::collections::{HashMap, HashSet};

fn main() {
    let (destinations, distances) = include_str!("input.txt").lines().fold(
        (HashSet::<&str>::new(), HashMap::<(&str, &str), u32>::new()),
        |(mut destinations, mut distances), line| {
            let (left, distance) = line.split_once(" = ").unwrap();
            let (d1, d2) = left.split_once(" to ").unwrap();
            destinations.insert(d1);
            destinations.insert(d2);
            let distance = distance.parse::<u32>().unwrap();
            distances.insert((d1, d2), distance);
            distances.insert((d2, d1), distance);
            (destinations, distances)
        },
    );
    let destinations = destinations.into_iter().collect::<Vec<&str>>();

    let steps = min_route(None, &destinations, &distances, true);
    println!("Part 1: {steps}");

    let steps = min_route(None, &destinations, &distances, false);
    println!("Part 2: {steps}");
}

fn min_route(
    start: Option<&str>,
    destinations: &[&str],
    distances: &HashMap<(&str, &str), u32>,
    min: bool,
) -> u32 {
    if destinations.len() == 1 {
        return distances[&(start.unwrap(), destinations[0])];
    }
    let results = (0..destinations.len()).map(|i| {
        let mut new_destinations = destinations.to_owned();
        let target = new_destinations.remove(i);
        let miles = if let Some(s) = start {
            distances[&(target, s)]
        } else {
            0
        };
        miles + min_route(Some(target), &new_destinations, distances, min)
    });
    if min {
        results.min().unwrap()
    } else {
        results.max().unwrap()
    }
}
