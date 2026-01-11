use std::{
    fs::File,
    io::{BufRead, BufReader},
    ops::RangeInclusive,
};

fn is_invalid_id(val: &i64) -> bool {
    let str_val = val.to_string();
    let bytes = str_val.as_bytes();

    bytes
        .split_at_checked(bytes.len() / 2)
        .is_some_and(|(left, right)| left == right)
}

fn find_invalid_ids(range: RangeInclusive<i64>) -> impl Iterator<Item = i64> {
    println!("for range {:?}", range);
    range
        .filter(|val| is_invalid_id(val))
        .inspect(|val| println!("-- {} is invalid", val))
        .into_iter()
}

fn find_sum_of_invalid_ids(lines: impl Iterator<Item = String>) -> i64 {
    lines
        .flat_map(|l| l.split(",").map(str::to_owned).collect::<Vec<String>>())
        .filter_map(|line| {
            println!("Splitting pair: {}", line);
            let parts: Vec<&str> = line.split('-').collect();
            if parts.len() != 2 {
                return None;
            }

            let start = parts[0]
                .parse::<i64>()
                .inspect_err(|e| println!("Error parsing start of range '{}': {}", line, e))
                .ok()?;
            let end = parts[1]
                .parse::<i64>()
                .inspect_err(|e| println!("Error parsing end of range '{}': {}", line, e))
                .ok()?;

            Some(find_invalid_ids(start..=end).sum::<i64>())
        })
        .sum()
}

pub fn run() {
    let file = File::open("input_d2.txt").expect("Unable to open file");
    let reader = BufReader::new(file);
    let line_reader = reader.lines();

    let sum_of_invalid_ids = find_sum_of_invalid_ids(line_reader.flatten());
    println!("The sum of invalid IDs is: {}", sum_of_invalid_ids);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_invalid_id() {
        // Given
        let invalid_ids = vec![11, 22, 99, 1010, 1188511885, 222222, 446446, 38593859];

        // When & Then
        for id in invalid_ids {
            assert!(is_invalid_id(&id));
        }
    }

    #[test]
    fn test_is_valid_id() {
        // Given
        let valid_ids = vec![0101, 123, 4567, 998, 1001, 222223, 1698523, 565656];

        // When & Then
        for id in valid_ids {
            assert!(!is_invalid_id(&id));
        }
    }

    #[test]
    fn test_find_invalid_ids() {
        // Given
        let range = vec![
            (11..=22, vec![11, 22]),
            (95..=115, vec![99]),
            (998..=1012, vec![1010]),
            (1188511880..=1188511890, vec![1188511885]),
            (222220..=222224, vec![222222]),
            (1698522..=1698528, vec![]),
            (446443..=446449, vec![446446]),
            (38593856..=38593862, vec![38593859]),
            (565653..=565659, vec![]),
            (824824821..=824824827, vec![]),
            (2121212118..=2121212124, vec![]),
        ];

        // When & Then
        for (input_range, expected_invalid_ids) in range {
            let invalid_ids: Vec<i64> = find_invalid_ids(input_range).collect();
            assert_eq!(invalid_ids, expected_invalid_ids);
        }
    }

    #[test]
    fn test_find_sum_of_invalid_ids() {
        // Given
        let ids = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";

        // When
        let sum = find_sum_of_invalid_ids(vec![ids.to_string()].into_iter());

        // Then
        assert_eq!(sum, 1227775554);
    }
}
