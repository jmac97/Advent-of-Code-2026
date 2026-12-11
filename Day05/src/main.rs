use std::{
    collections::{HashSet, VecDeque},
    fs::read_to_string,
};

const MULTIPLY: char = '*';
const DIVIDE: char = '/';
const REPLACE: char = '>';
const OCTAL: &str = "oct";
const BACKSPACE: &str = "bksp";

fn file_as_vector_of_strings(filename: &str) -> Vec<String> {
    read_to_string(filename)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

fn get_number_from_button(button: &str) -> u32 {
    let mut num = String::new();
    for value in button.chars() {
        if value.is_ascii_digit() {
            num.push(value);
        }
    }
    num.parse().unwrap()
}

fn replace_number(button: &str, current_display: u32) -> u32 {
    let left_side = button.chars().collect::<Vec<char>>()[1];
    let right_side = button.chars().collect::<Vec<char>>()[4];
    let display = current_display.to_string();
    let mut new_display = String::new();

    for digit in display.chars() {
        if digit == left_side {
            new_display.push(right_side);
        } else {
            new_display.push(digit);
        }
    }

    new_display.parse().unwrap()
}

fn decimal_to_octal(number: u32) -> String {
    let mut octal = String::new();

    let mut num = number;
    while num > 0 {
        octal.insert_str(0, &(num % 8).to_string());
        num /= 8;
    }

    if octal.is_empty() {
        return "0".to_string();
    }
    octal
}

fn calculate_display(button_sequence: Vec<&str>) -> u32 {
    let mut display = 0;
    for string in button_sequence {
        if string.contains(MULTIPLY) {
            display *= get_number_from_button(string);
        } else if string.contains(DIVIDE) {
            display /= get_number_from_button(string);
        } else if string.contains(REPLACE) {
            display = replace_number(string, display);
        } else if string.contains(OCTAL) {
            display = decimal_to_octal(display).parse().unwrap();
        } else if string.contains(BACKSPACE) {
            let mut new_display = display.to_string();
            new_display.pop();
            if new_display.is_empty() {
                display = 0;
            } else {
                display = new_display.parse().unwrap();
            }
        } else {
            if display == 0 {
                display = get_number_from_button(string);
            } else {
                let mut new_display: String = display.to_string();
                new_display.push_str(&get_number_from_button(string).to_string());
                display = new_display.parse().unwrap();
            }
        }
        println!("     {string} --> {display}");
    }

    display
}

fn calculate_display_cut_at_four(current_display: u32, button_sequence: &str) -> u32 {
    let mut display = current_display;
    if button_sequence.contains(MULTIPLY) {
        let new_number = display * get_number_from_button(button_sequence);
        if new_number < 10000 {
            display = new_number
        }
    } else if button_sequence.contains(DIVIDE) {
        let new_number = display / get_number_from_button(button_sequence);
        if new_number < 10000 {
            display = new_number;
        }
    } else if button_sequence.contains(REPLACE) {
        let new_number = replace_number(button_sequence, display);
        if new_number < 10000 {
            display = new_number;
        }
    } else if button_sequence.contains(OCTAL) {
        let new_number = decimal_to_octal(display).parse().unwrap();
        if new_number < 10000 {
            display = new_number;
        }
    } else if button_sequence.contains(BACKSPACE) {
        let mut new_display = display.to_string();
        new_display.pop();
        if new_display.is_empty() {
            display = 0;
        } else {
            display = new_display.parse().unwrap();
        }
    } else {
        if display == 0 {
            display = get_number_from_button(button_sequence);
        } else {
            let mut new_display: String = display.to_string();
            new_display.push_str(&get_number_from_button(button_sequence).to_string());
            if new_display.len() <= 4 {
                display = new_display.parse().unwrap();
            }
        }
    }

    display
}

fn sum_of_buttons(filename: &str) -> u32 {
    let available_buttons = file_as_vector_of_strings(filename);
    let list_of_buttons = available_buttons[0]
        .split_ascii_whitespace()
        .collect::<Vec<&str>>();

    let mut display_options = HashSet::new();

    // for first_press in list_of_buttons.clone() {
    //     for second_press in list_of_buttons.clone() {
    //         for third_press in list_of_buttons.clone() {
    //             println!("{first_press}, {second_press}, {third_press}");
    //             display_options.insert(calculate_display(vec![
    //                 first_press,
    //                 second_press,
    //                 third_press,
    //             ]));
    //         }
    //     }
    // }

    display_options.insert(0);
    let mut displays = VecDeque::from([0]);

    while !displays.is_empty() {
        let current = displays.pop_front().unwrap();
        for button in list_of_buttons.clone() {
            let new_display = calculate_display_cut_at_four(current, button);
            if display_options.insert(new_display) {
                displays.push_back(new_display);
            }
        }
    }

    display_options.iter().sum()

    // let mut display_sum = 0;
    // for display in display_options {
    //     // println!("{display}");
    //     display_sum += display;
    // }

    // display_sum
}

fn main() {
    println!("{}", sum_of_buttons("data/input.txt"));
}
