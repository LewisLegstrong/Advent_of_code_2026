use std::collections::HashMap;
use std::collections::VecDeque;

fn get_count(path: &str) -> HashMap<u32, u32> {
    let mut ids_hm = HashMap::new();

    let ids = std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter_map(|line| line.to_string().parse::<u32>().ok())
        .collect::<Vec<u32>>();

    for id in ids {
        ids_hm
            .entry(id)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }
    ids_hm
}

#[derive(Clone)]
struct IdRepCount {
    key: u32,
    value: u32,
}

fn multiply_keys(map: &HashMap<u32, u32>, operation: bool) -> u32 {
    let mut vec: VecDeque<IdRepCount> = VecDeque::new();
    let mut new_id = IdRepCount { key: 0, value: 0 };

    for (k, v) in map {
        if vec.is_empty() {
            new_id.key = *k;
            new_id.value = *v;
            vec.push_front(new_id.clone());
        } else {
            for i in 0..vec.len() {
                if operation {
                    if *v > vec[i].value {
                        new_id.key = *k;
                        new_id.value = *v;
                        vec.push_front(new_id.clone());
                        break;
                    }
                } else {
                    if *v < vec[i].value {
                        new_id.key = *k;
                        new_id.value = *v;
                        vec.push_front(new_id.clone());
                        break;
                    }
                }
            }
        }
        if vec.len() > 3 {
            vec.pop_back();
        }
    }
    return vec[0].key * vec[1].key * vec[2].key;
}

fn main() {
    let path = "/home/luis/Projects/aoc_2026/day01/input/input.txt";
    let counted_numbers = get_count(path);

    println!(
        "The value for Part1 is: {}",
        multiply_keys(&counted_numbers, true)
    );

    println!(
        "The value for Part2 is: {}",
        multiply_keys(&counted_numbers, false)
    );

    // [x] Convert to int
    // [x] Create a map of int, int
    // [x] Create a flow that reads the input
    // if value in vector
    // count ++
    // if value not in vector
    // add to map with count = 1
}
