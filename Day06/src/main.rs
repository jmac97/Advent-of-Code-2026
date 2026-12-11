use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::read_to_string,
};

// struct LightNode {
//     light: String,
//     neighbors: Vec<LightNode>,
// }

// impl LightNode {
//     fn new(light: String, neighbors: Vec<LightNode>) -> Self {
//         Self {
//             light: light,
//             neighbors: neighbors,
//         }
//     }
// }

fn file_as_vector_of_strings(filename: &str) -> Vec<String> {
    read_to_string(filename)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

fn find_middle_light(filename: &str) {
    // collect all nodes and neighbors in a set
    let list_of_lights: Vec<String> = file_as_vector_of_strings(filename);
    let mut light_nodes: HashMap<String, HashSet<String>> = HashMap::new();

    for light in list_of_lights {
        let node_and_connections: Vec<String> =
            light.split("-").map(|string| string.to_string()).collect();
        let node_neighbors: HashSet<String> = node_and_connections[1]
            .split(",")
            .map(|string| string.to_string())
            .collect();
        let main_node = node_and_connections[0].clone();

        let node = light_nodes
            .entry(main_node.clone())
            .or_insert(node_neighbors.clone());

        node.extend(node_neighbors.clone());

        for neighbors in node_neighbors {
            let neighbor_node = light_nodes
                .entry(neighbors)
                .or_insert(HashSet::from([main_node.clone()]));
            neighbor_node.extend(HashSet::from([main_node.clone()]));
        }
    }

    // find nodes with two neighbors, these are the corners
    let mut nodes_with_two_neighbors = light_nodes
        .clone()
        .extract_if(|_, value| value.len() == 2)
        .collect::<HashMap<String, HashSet<String>>>();
    // find nodes with four neighbors, these are only center options
    let center_options = light_nodes
        .clone()
        .extract_if(|_key, value| value.len() == 4)
        .collect::<HashMap<String, HashSet<String>>>()
        .keys()
        .map(|key| key.clone())
        .collect::<Vec<String>>();

    // find node with equal path to all corners
    for starting_node in center_options {
        let mut distance_to_corner = 0;
        let mut corner_found = true;

        for (corner, _) in &mut nodes_with_two_neighbors {
            if corner_found {
                let mut nodes: VecDeque<String> = VecDeque::from([starting_node.clone()]);
                let mut visited_light_nodes: HashSet<String> = HashSet::new();

                while !nodes.is_empty() {
                    let current = nodes.pop_front().unwrap();
                    if current == *corner {
                        if distance_to_corner == 0 {
                            distance_to_corner = visited_light_nodes.len();
                        } else if distance_to_corner != visited_light_nodes.len() {
                            corner_found = false;
                        }
                        break;
                    }

                    for neighbor in light_nodes.get(&current).unwrap() {
                        if visited_light_nodes.insert(neighbor.clone()) {
                            nodes.push_back(neighbor.clone());
                        }
                    }
                }
            }
        }
        if corner_found {
            println!("{starting_node}");
            break;
        }
    }
}

fn get_coordinates_from_id(filename: &str, id: &str) {
    // collect all nodes and neighbors in a set
    let list_of_lights: Vec<String> = file_as_vector_of_strings(filename);
    let mut light_nodes: HashMap<String, HashSet<String>> = HashMap::new();

    for light in list_of_lights {
        let node_and_connections: Vec<String> =
            light.split("-").map(|string| string.to_string()).collect();
        let node_neighbors: HashSet<String> = node_and_connections[1]
            .split(",")
            .map(|string| string.to_string())
            .collect();
        let main_node = node_and_connections[0].clone();

        let node = light_nodes
            .entry(main_node.clone())
            .or_insert(node_neighbors.clone());

        node.extend(node_neighbors.clone());

        for neighbors in node_neighbors {
            let neighbor_node = light_nodes
                .entry(neighbors)
                .or_insert(HashSet::from([main_node.clone()]));
            neighbor_node.extend(HashSet::from([main_node.clone()]));
        }
    }

    // find nodes with two neighbors, these are the corners
    let mut nodes_with_two_neighbors = light_nodes
        .clone()
        .extract_if(|_, value| value.len() == 2)
        .collect::<HashMap<String, HashSet<String>>>();

    // get the distances to each known id
    let mut known_nodes: Vec<(String, (i32, i32))> = Vec::from([
        (String::from("1"), (47, 30)),
        (String::from("2"), (29, 59)),
        (String::from("3"), (56, 35)),
    ]);

    let mut distances: Vec<i32> = Vec::new();
    for (known_id, coordinates) in known_nodes.clone() {
        let mut visited_nodes = HashMap::from([(id.to_string(), 0)]);
        let mut nodes = VecDeque::from([id.to_string()]);

        while !nodes.is_empty() {
            let current = nodes.pop_front().unwrap();
            let current_distance = *visited_nodes.clone().get(&current).unwrap();

            if current == known_id.to_string() {
                distances.push(current_distance);
                break;
            }

            for neighbor in light_nodes.get(&current).unwrap() {
                if !visited_nodes.clone().contains_key(neighbor) {
                    visited_nodes.insert(neighbor.clone(), current_distance.clone() + 1);
                    nodes.push_back(neighbor.clone());
                }
            }
        }
    }

    let manhattan_distance =
        |(ax, ay): (i32, i32), (bx, by): (i32, i32)| (ax - bx).abs() + (ay - by).abs();
    let (knownx, knowny) = known_nodes[0].1;
    let max_distance = *distances.iter().max().unwrap();

    for x in (knownx - max_distance)..=(knownx + max_distance) {
        for y in (knowny - max_distance)..=(knowny + max_distance) {
            if known_nodes
                .iter()
                .zip(&distances)
                .take(3)
                .all(|((k, (kx, ky)), &d)| manhattan_distance((x, y), (*kx, *ky)) == d)
            {
                println!("{x},{y}");
            }
        }
    }
}

fn main() {
    // find_middle_light("data/input.txt");
    get_coordinates_from_id("data/input.txt", "2026");
}
