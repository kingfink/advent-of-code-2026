use std::collections::HashMap;
use std::fs;

fn product_of_keys(items: &[(&str, i32)]) -> i64 {
    items.iter().map(|item| item.0.parse::<i64>().unwrap()).product()
}

fn main() {
    let input = fs::read_to_string("inputs/day-01.txt").expect("Failed to read input file!");
    
    let mut items = HashMap::<&str, i32>::new();

    for line in input.lines() {
        *items.entry(line).or_insert(0) += 1;
    }

    let mut sorted: Vec<(&str, i32)> = items.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));

    let top_3 = &sorted[..3];
    println!("Top 3 Items: {:?}, Product: {}", top_3, product_of_keys(top_3));

    let bottom_3 = &sorted[sorted.len() - 3..];
    println!("Bottom 3 Items: {:?}, Product: {}", bottom_3, product_of_keys(bottom_3));
}