use std::fs::read_to_string;

const TREE: char = '#';

fn file_as_vector_of_strings(filename: &str) -> Vec<String> {
    read_to_string(filename)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

fn find_grid_aligned_squares(filename: &str) -> u32 {
    let map = file_as_vector_of_strings(filename);
    let mut square_count = 0;

    // Go row by row..
    for (row_index, row) in map.iter().enumerate() {
        // except for last row.
        if row_index < map.len() - 1 {
            // Within the row, check if the character is a tree.
            // This is the top left corner.
            for (top_left_corner_index, character) in row.chars().enumerate() {
                if character == TREE {
                    // Get everything in the row that's to the right of the tree
                    let (_, right) = row.split_at(top_left_corner_index + 1);

                    // For the rest of the row, check for another tree.
                    // This is the top right corner.
                    for (top_right_corner_index, next_character) in right.chars().enumerate() {
                        if next_character == TREE {
                            // Grab the distance between the first tree and this tree
                            let next_tree_x = top_right_corner_index + 1;

                            // The calculated bottom row # of the square is [character row] + [character x distance to right corner]
                            // Or row_index + next_tree_x
                            // Check first that the bottom row exists in the map, otherwise there's no square.
                            if row_index + next_tree_x < map.len() {
                                // Get the bottom row as a vector of characters
                                let bottom_row =
                                    map[row_index + next_tree_x].chars().collect::<Vec<char>>();

                                // The bottom left tree is in this row at the first tree's index
                                if bottom_row[top_left_corner_index] == TREE {
                                    // The bottom right tree is in this row at the second tree's index
                                    if bottom_row[top_left_corner_index + next_tree_x] == TREE {
                                        square_count += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    square_count
}

fn get_distance_between_points(point1: usize, point2: usize, rows: usize) -> isize {
    // sqrt ((x2-x1)^2 + (y2-y1)^2)
    let x2 = (point2 % rows) as isize;
    let x1 = (point1 % rows) as isize;
    let y2 = (point2 / rows) as isize;
    let y1 = (point1 / rows) as isize;

    (x2 - x1).pow(2) + (y2 - y1).pow(2)
}

fn find_squares_non_grid_aligned(filename: &str) -> u32 {
    let map = file_as_vector_of_strings(filename);
    let flat_map: Vec<char> = map.iter().flat_map(|row| row.chars()).collect();
    let row_len = map[0].len();
    let mut square_count = 0;

    // Go character by character..
    for (top_tree, character) in flat_map.iter().enumerate() {
        // Check if the character is a tree.
        // This is the top left corner.
        if *character == TREE {
            // Get everything that's to the right of the tree
            let (_, right) = flat_map.split_at(top_tree + 1);

            // Check for another tree.
            for (top_right_corner_index, next_character) in right.iter().enumerate() {
                if *next_character == TREE {
                    // Grab the distance between the first tree and this tree
                    let second_tree = top_right_corner_index + 1;

                    // Get distance between these points
                    let distance =
                        get_distance_between_points(top_tree, top_tree + second_tree, row_len);

                    // Get the middle tree
                    let (_, middle) = right.split_at(second_tree);
                    for (middle_index, middle_tree) in middle.iter().enumerate() {
                        if *middle_tree == TREE {
                            let third_tree = middle_index + 1;
                            // Check distance
                            if distance
                                == get_distance_between_points(
                                    top_tree,
                                    top_tree + second_tree + third_tree,
                                    row_len,
                                )
                            {
                                // Check if bottom tree is where it's supposed to be
                                let (_, last) = middle.split_at(third_tree);
                                for (last_index, last_tree) in last.iter().enumerate() {
                                    if *last_tree == TREE {
                                        let fourth_tree = last_index + 1;
                                        if distance
                                            == get_distance_between_points(
                                                top_tree + second_tree,
                                                top_tree + second_tree + third_tree + fourth_tree,
                                                row_len,
                                            )
                                            && distance
                                                == get_distance_between_points(
                                                    top_tree + second_tree + third_tree,
                                                    top_tree
                                                        + second_tree
                                                        + third_tree
                                                        + fourth_tree,
                                                    row_len,
                                                )
                                            && get_distance_between_points(
                                                top_tree + second_tree,
                                                top_tree + second_tree + third_tree,
                                                row_len,
                                            ) == get_distance_between_points(
                                                top_tree,
                                                top_tree + second_tree + third_tree + fourth_tree,
                                                row_len,
                                            )
                                        {
                                            square_count += 1;
                                            println!(
                                                "{}: ({}) , ({}) , ({}) , ({})",
                                                distance,
                                                top_tree,
                                                second_tree + top_tree,
                                                top_tree + second_tree + third_tree,
                                                top_tree + second_tree + third_tree + fourth_tree
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    square_count
}

fn main() {
    println!(
        "Square count: {}",
        find_grid_aligned_squares("data/input.txt")
    );
    println!(
        "Square count: {}",
        find_squares_non_grid_aligned("data/input.txt")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_contains_one_square() {
        assert_eq!(find_grid_aligned_squares("data/example1.txt"), 1);
        assert_eq!(find_grid_aligned_squares("data/example2.txt"), 1);
        assert_eq!(find_grid_aligned_squares("data/example3.txt"), 1);
        assert_eq!(find_grid_aligned_squares("data/example4.txt"), 1);
    }

    #[test]
    fn map_contains_two_squares() {
        assert_eq!(find_grid_aligned_squares("data/example5.txt"), 2);
        assert_eq!(find_grid_aligned_squares("data/example6.txt"), 2);
        assert_eq!(find_grid_aligned_squares("data/example7.txt"), 2);
        assert_eq!(find_grid_aligned_squares("data/example8.txt"), 2);
    }

    #[test]
    fn map_contains_five_squares() {
        assert_eq!(find_grid_aligned_squares("data/example9.txt"), 5);
    }

    #[test]
    fn map_contains_thirty_squares() {
        assert_eq!(find_grid_aligned_squares("data/example10.txt"), 30);
    }

    #[test]
    fn nonaligned_contains_one_square() {
        assert_eq!(find_squares_non_grid_aligned("data/example11.txt"), 1);
        assert_eq!(find_squares_non_grid_aligned("data/example12.txt"), 1);
        assert_eq!(find_squares_non_grid_aligned("data/example13.txt"), 1);
        assert_eq!(find_squares_non_grid_aligned("data/example14.txt"), 1);
    }

    #[test]
    fn nonaligned_contains_six_squares() {
        assert_eq!(find_squares_non_grid_aligned("data/example15.txt"), 6);
        assert_eq!(find_squares_non_grid_aligned("data/example16.txt"), 6);
    }

    #[test]
    fn nonaligned_contains_five_squares() {
        assert_eq!(find_squares_non_grid_aligned("data/example17.txt"), 5);
    }

    #[test]
    fn nonaligned_contains_thirty_squares() {
        assert_eq!(find_squares_non_grid_aligned("data/example18.txt"), 196);
    }

    #[test]
    #[cfg(feature = "private")]
    fn part_one_test() {
        assert_eq!(find_squares_grid_aligned("data/input.txt"), 275);
    }

    #[test]
    #[cfg(feature = "private")]
    fn find_distance_part2() {
        assert_eq!(find_squares_non_grid_aligned("data/input.txt"), 906);
    }
}
