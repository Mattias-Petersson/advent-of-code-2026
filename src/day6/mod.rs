use std::{
    collections::{HashMap, VecDeque},
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

pub fn exercise() {
    let input = read_input("src/day6/input.txt").unwrap();
    let center = input
        .keys()
        .min_by_key(|&&node| distance_max(&input, node))
        .unwrap();

    println!("Center: {}", center);
}

fn read_input(input_path: &str) -> Result<HashMap<u64, Vec<u64>>, Box<dyn Error>> {
    let file = File::open(input_path)?;
    let reader = BufReader::new(file);
    let mut res: HashMap<u64, Vec<u64>> = HashMap::new();
    for line in reader.lines() {
        let line = line?;
        let split_str = line.split_once('-').ok_or("Failed to read")?;
        let idx = split_str.0.parse::<u64>()?;
        for t in split_str.1.split(',') {
            let idx_new = t.parse::<u64>()?;
            res.entry(idx).or_default().push(idx_new);
            res.entry(idx_new).or_default().push(idx);
        }
    }
    Ok(res)
}

fn distance_max(graph: &HashMap<u64, Vec<u64>>, start: u64) -> usize {
    let mut visited = HashMap::new();
    let mut queue = VecDeque::new();

    visited.insert(start, 0);
    queue.push_back(start);

    let mut max_distance = 0;

    while let Some(current) = queue.pop_front() {
        let distance = visited[&current];
        max_distance = max_distance.max(distance);

        for neighbor in &graph[&current] {
            if !visited.contains_key(neighbor) {
                visited.insert(*neighbor, distance + 1);
                queue.push_back(*neighbor);
            }
        }
    }

    max_distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        let input = read_input("src/day6/test_input.txt").unwrap();
        let center = input
            .keys()
            .min_by_key(|&&node| distance_max(&input, node))
            .unwrap();
        assert_eq!(*center, 6);
    }
}
