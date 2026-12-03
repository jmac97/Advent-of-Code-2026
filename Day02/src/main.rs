use std::{
    collections::{HashMap, VecDeque},
    fs::read_to_string,
};

fn file_as_vector(filename: &str) -> String {
    read_to_string(filename).unwrap().lines().collect()
}

fn find_robot_distance(positions: String) -> u32 {
    let mut move_commands = VecDeque::from(['o', 'y', 'g', 'b', 'v', 'r']);

    let mut distance_moved = 0;
    let mut index = 1;

    for command in positions.chars() {
        for _current in 0..move_commands.len() {
            let pos = move_commands.pop_front().unwrap();
            if pos == command {
                distance_moved = distance_moved + index;
                println!("Index: {}, Move: {}        ", index, distance_moved);
                index = 1;
                move_commands.push_back(pos);
                break;
            } else {
                index += 1;
                move_commands.push_back(pos);
            }
        }
    }

    distance_moved
}

fn find_robot_distance_from_file(filename: &str) -> u32 {
    let commands = file_as_vector(filename);
    find_robot_distance(commands)
}

fn rearrange_for_max_distance(positions: String) -> String {
    let mut command_count = HashMap::new();
    let move_commands = VecDeque::from(['r', 'v', 'b', 'g', 'y', 'o']);

    for command in positions.chars() {
        command_count
            .entry(command)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    let mut rearranged_commands = String::new();
    for letter in move_commands {
        if command_count.contains_key(&letter) {
            let count = *command_count.get(&letter).unwrap();
            for _ in 0..count {
                rearranged_commands.push(letter);
            }
        }
    }

    println!("{}", rearranged_commands);
    rearranged_commands
}

fn find_maximized_robot_distance(filename: &str) -> u32 {
    let commands = file_as_vector(filename);
    let new_commands = rearrange_for_max_distance(commands);
    find_robot_distance(new_commands)
}

fn main() {
    println!("{}", find_robot_distance_from_file("data/input.txt"));
    println!("{}", find_maximized_robot_distance("data/input.txt"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_distance_example1() {
        assert_eq!(find_robot_distance_from_file("data/example1.txt"), 11);
    }

    #[test]
    fn find_distance_example2() {
        assert_eq!(find_robot_distance_from_file("data/example2.txt"), 30);
    }

    #[test]
    fn find_distance_example3() {
        assert_eq!(find_robot_distance_from_file("data/example3.txt"), 35);
    }

    #[test]
    fn find_distance_example4() {
        assert_eq!(find_maximized_robot_distance("data/example4.txt"), 32);
    }

    #[test]
    fn find_distance_example5() {
        assert_eq!(find_maximized_robot_distance("data/example5.txt"), 33);
    }

    #[test]
    fn find_distance_example6() {
        assert_eq!(find_maximized_robot_distance("data/example6.txt"), 55);
    }

    #[test]
    fn find_distance_example7() {
        assert_eq!(find_maximized_robot_distance("data/example7.txt"), 103);
    }

    #[test]
    #[cfg(feature = "private")]
    fn find_distance_part1() {
        assert_eq!(find_robot_distance_from_file("data/input.txt"), 3625);
    }

    #[test]
    #[cfg(feature = "private")]
    fn find_distance_part2() {
        assert_eq!(find_maximized_robot_distance("data/input.txt"), 6007);
    }
}
