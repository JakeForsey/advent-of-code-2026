use std::collections::HashMap;

fn main() {
    let path = "./inputs/01.txt";
    part1(path).expect("part1 should succeed");
    part2(path).expect("part2 should succeed");
}

fn part1(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let input = std::fs::read_to_string(path).unwrap();

    let mut counts: HashMap<usize, usize> = HashMap::new();
    for line in input.split("\n") {
        let value = line.parse()?;
        let count = counts.get(&value).unwrap_or(&0);
        counts.insert(value, count + 1);
    }

    let mut counts: Vec<(&usize, &usize)> = counts.iter().collect();
    counts.sort_by_key(|(_value, count)| **count);

    let mut result = 1;
    for (value, _count) in counts.into_iter().rev().take(3) {
        result *= value
    };

    println!("part 1: {result}");

    Ok(())
}

fn part2(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let input = std::fs::read_to_string(path).unwrap();

    let mut counts: HashMap<usize, usize> = HashMap::new();
    for line in input.split("\n") {
        let value = line.parse()?;
        let count = counts.get(&value).unwrap_or(&0);
        counts.insert(value, count + 1);
    }

    let mut counts: Vec<(&usize, &usize)> = counts.iter().collect();
    counts.sort_by_key(|(_value, count)| **count);

    let mut result = 1;
    for (value, _count) in counts.into_iter().take(3) {
        result *= value
    };

    println!("part 2: {result}");

    Ok(())
}