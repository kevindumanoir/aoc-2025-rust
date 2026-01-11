use std::{
    fs::File,
    io::{BufRead, BufReader, Lines},
};

#[derive(Debug)]
enum Rotation {
    Left,
    Right,
}

#[derive(Debug)]
struct Command {
    position: i32,
    rotation: Rotation,
    increment: i32,
}

type DialPositionAndZeroCount = (i32, i32);

const TOTAL_DIAL_VALUES: i32 = 100;
const INITIAL_DIAL_POSITION: i32 = 50;
const PASS_DIAL_POSITION: i32 = 0;

fn parse_rotation(position: i32, input: &str) -> Option<Command> {
    let rotation_identifier = input[..1].chars().next()?;
    let increment = &input[1..].parse::<i32>().ok()?;
    let command = match rotation_identifier {
        'L' => Some(Command {
            position: position,
            rotation: Rotation::Left,
            increment: *increment,
        }),
        'R' => Some(Command {
            position: position,
            rotation: Rotation::Right,
            increment: *increment,
        }),
        _ => None,
    };

    //println!("Parsed command: {:#?}", command);

    command
}

fn get_next_arrow_value(position: i32, command: &str) -> Option<DialPositionAndZeroCount> {
    parse_rotation(position, command).map(|value| {
        let delta = match value.rotation {
            Rotation::Left => value.position - value.increment,
            Rotation::Right => value.position + value.increment,
        };

        let modded_delta = delta % TOTAL_DIAL_VALUES;

        // Sign should be checked on delta with applied modulo. If not, negative values with an empty rest (-100, -200, etc.) will produce incorrect positions (100).
        let new_position = if modded_delta >= 0 {
            modded_delta
        } else {
            TOTAL_DIAL_VALUES + modded_delta
        };

        let mut number_of_turns = match delta {
            0 => 1, // If delta is zero, it means we are ecountering 0 even if we are not making a full turn.
            d if d > PASS_DIAL_POSITION && d < TOTAL_DIAL_VALUES => 0,
            d if d < PASS_DIAL_POSITION => 1 + delta.abs() / TOTAL_DIAL_VALUES, // If delta is negative, we have crossed 0 at least once plus the number of full turns.
            _ => delta.abs() / TOTAL_DIAL_VALUES,
        };

        // If we made less than a full turn in left rotation and started from zero, we did not actually cross zero. One turn should be removed.
        if delta < PASS_DIAL_POSITION && position == PASS_DIAL_POSITION {
            number_of_turns -= 1;
        }

        println!(
            "From position {} with command {:?}, moving to {} with {} turns",
            position, value, new_position, number_of_turns
        );

        (new_position, number_of_turns)
    })
}

fn find_pass(commands: Lines<BufReader<File>>) -> i32 {
    let password = commands.flatten().fold(
        Some((INITIAL_DIAL_POSITION, 0)),
        |dial_and_zeros, command| {
            dial_and_zeros.and_then(|(position, zeros)| {
                get_next_arrow_value(position, command.as_str())
                    .map(|(new_position, new_zeros)| (new_position, zeros + new_zeros))
            })
        },
    );

    password
        .map(|(_, zero_count)| zero_count)
        .expect("No password could be determined.")
}

fn main() {
    println!("Hello, world!");

    let file = File::open("input.txt").expect("Unable to open file");
    let reader = BufReader::new(file);
    let line_reader = reader.lines();

    let password = find_pass(line_reader);
    println!("The password is: {}", password);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_next_arrow_value() {
        let test_cases = vec![
            (50, "L68", (82, 1)),
            (82, "L30", (52, 0)),
            (52, "R48", (0, 1)),
            (0, "L5", (95, 0)),
            (95, "R60", (55, 1)),
            (55, "L55", (0, 1)),
            (0, "L1", (99, 0)),
            (99, "L99", (0, 1)),
            (0, "R14", (14, 0)),
            (14, "L82", (32, 1)),
            (55, "L156", (99, 2)),
            (0, "R200", (0, 2)),
            (0, "R100", (0, 1)),
            (0, "L100", (0, 1)),
            (0, "L102", (98, 1)),
        ];
        for (position, command, expected) in test_cases {
            let result = get_next_arrow_value(position, command).unwrap();
            assert_eq!(
                result, expected,
                "Failed for position: {}, command: {}",
                position, command
            );
        }
    }
}
