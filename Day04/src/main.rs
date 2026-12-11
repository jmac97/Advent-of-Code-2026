use std::{collections::HashSet, fs::read_to_string};

fn file_as_vector_of_strings(filename: &str) -> Vec<String> {
    read_to_string(filename)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

fn count_min_repeats(filename: &str, flatten: bool) -> u32 {
    let barcodes = file_as_vector_of_strings(filename);

    let mut sum_of_steps = 0;
    for barcode in barcodes {
        println!("{}", barcode);

        // get unique colors in the code
        let mut unique_colors = HashSet::new();
        for letter in barcode.chars() {
            if letter != '?' {
                unique_colors.insert(letter);
            }
        }

        let min_sequence_len = unique_colors.len();
        if min_sequence_len == 0 {
            sum_of_steps += 1;
            continue;
        }

        let bytes = barcode.as_bytes();
        for chunk in min_sequence_len..=bytes.len() {
            let mut fits = true;

            for start in 0..chunk {
                let mut group_color: Option<u8> = None;
                let mut pos = start;
                while pos < bytes.len() {
                    let c = bytes[pos];
                    if c != b'?' {
                        match group_color {
                            None => group_color = Some(c), // first known color in this group
                            Some(g) if g != c => {
                                fits = false;
                                break;
                            } // conflict
                            _ => {}
                        }
                    }
                    pos += chunk;
                }
                if !fits {
                    break;
                }
            }

            if fits {
                sum_of_steps += chunk;
                break;
            }
        }
    }

    sum_of_steps as u32
}

fn count_min_repeats2(filename: &str) -> u32 {
    let barcodes = file_as_vector_of_strings(filename);

    let mut flatten_codes = String::new();
    for string in barcodes {
        flatten_codes.push_str(&string);
    }

    let mut sum_of_steps = 0;

    // get unique colors in the code
    let mut unique_colors = HashSet::new();
    for letter in flatten_codes.chars() {
        if letter != '?' {
            unique_colors.insert(letter);
        }
    }

    let min_sequence_len = unique_colors.len();
    if min_sequence_len == 0 {
        return 1;
    }

    let bytes = flatten_codes.as_bytes();
    for chunk in min_sequence_len..=bytes.len() {
        let mut fits = true;

        for start in 0..chunk {
            let mut group_color: Option<u8> = None;
            let mut pos = start;
            while pos < bytes.len() {
                let c = bytes[pos];
                if c != b'?' {
                    match group_color {
                        None => group_color = Some(c), // first known color in this group
                        Some(g) if g != c => {
                            fits = false;
                            break;
                        } // conflict
                        _ => {}
                    }
                }
                pos += chunk;
            }
            if !fits {
                break;
            }
        }

        if fits {
            sum_of_steps += chunk;
            break;
        }
    }

    sum_of_steps as u32
}

fn main() {
    println!("{}", count_min_repeats2("data/input.txt"));
}
