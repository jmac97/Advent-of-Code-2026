use std::collections::HashMap;
use std::fs::read_to_string;

fn file_as_int_vector(filename: &str) -> Vec<i32> {
    read_to_string(filename)
        .unwrap()
        .lines()
        .map(|id| id.parse().unwrap())
        .collect::<Vec<i32>>()
}

fn id_vector_to_hashmap(ids: Vec<i32>) -> HashMap<i32, i32> {
    let mut id_map = HashMap::new();

    for id in ids {
        id_map
            .entry(id)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    id_map
}

fn find_most_common(filename: &str) -> i32 {
    let file_contents = file_as_int_vector(filename);
    let mut ids = id_vector_to_hashmap(file_contents);
    let mut amounts = ids.clone().into_values().collect::<Vec<_>>();
    amounts.sort();

    let highest_amounts: [i32; 3] = amounts[(amounts.len() - 3)..amounts.len()]
        .try_into()
        .unwrap();

    ids.extract_if(|_id, amount| *amount >= highest_amounts[0])
        .collect::<HashMap<_, _>>()
        .into_keys()
        .product()
}

fn find_least_common(filename: &str) -> i32 {
    let file_contents = file_as_int_vector(filename);
    let mut ids = id_vector_to_hashmap(file_contents);
    let mut amounts = ids.clone().into_values().collect::<Vec<_>>();
    amounts.sort();
    let highest_amounts: [i32; 3] = amounts[0..3].try_into().unwrap();

    ids.extract_if(|_id, amount| *amount <= highest_amounts[2])
        .collect::<HashMap<_, _>>()
        .into_keys()
        .product()
}

fn main() {
    println!("{}", find_most_common("data/input.txt"));
    println!("{}", find_least_common("data/input.txt"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_most_common_example() {
        assert_eq!(find_most_common("data/example.txt"), 186276);
    }

    #[test]
    #[cfg(feature = "private")]
    fn find_most_common_input() {
        assert_eq!(find_most_common("data/input.txt"), 51261734);
    }

    #[test]
    fn find_least_common_example() {
        assert_eq!(find_least_common("data/example.txt"), 193050);
    }

    #[test]
    #[cfg(feature = "private")]
    fn find_least_common_input() {
        assert_eq!(find_least_common("data/input.txt"), 317759715);
    }
}
