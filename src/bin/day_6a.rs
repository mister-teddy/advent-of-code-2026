use std::collections::{HashMap, HashSet};

use advent_of_code_2026::get_input;

fn main() {
    let list = get_input();
    let mut map: HashMap<usize, HashSet<usize>> = HashMap::new();
    for line in list.lines() {
        let (key, comma_list) = line.split_once("-").unwrap();
        let links = comma_list
            .split(",")
            .map(|v| v.parse().unwrap())
            .collect::<HashSet<usize>>();
        map.insert(key.parse().unwrap(), links);
    }
    for (key, links) in map.clone() {
        for link in links {
            map.entry(link).and_modify(|set| {
                set.insert(key.clone());
            });
        }
    }

    let edges: Vec<usize> = map
        .iter()
        .filter(|(_key, links)| links.len() == 3)
        .map(|(key, _value)| *key)
        .collect();

    let distance = |from: &usize, to: &usize| -> usize {
        let mut queue = vec![from];
        let mut distances = vec![0usize];
        let mut i = 0;
        while queue[i] != to {
            if let Some(links) = map.get(queue[i]) {
                for link in links {
                    if !queue.contains(&link) {
                        queue.push(link);
                        distances.push(distances[i] + 1);
                    }
                }
            }
            i += 1;
        }
        return *distances.last().unwrap();
    };

    let max_distance = |key: &usize| {
        let res = edges.iter().map(|edge| distance(key, edge)).max().unwrap();
        println!("max distance of {key} is {res}");
        res
    };

    let max_distances: HashMap<&usize, usize> =
        map.keys().map(|key| (key, max_distance(key))).collect();

    let res = max_distances
        .iter()
        .min_by_key(|(_, value)| *value)
        .unwrap()
        .0;

    println!("{}", res);
}
