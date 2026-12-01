use std::{
    collections::HashMap,
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

pub fn exercise() {
    match get_sorted_list() {
        Ok(_) => {}
        Err(e) => panic!("error {e}"),
    }
}

fn get_sorted_list() -> Result<(), Box<dyn Error>> {
    let file = File::open("src/day1/input.txt")?;
    let reader = BufReader::new(file);
    let mut map: HashMap<u64, u64> = HashMap::new();
    for line in reader.lines() {
        let val = line?.parse()?;
        map.entry(val).and_modify(|e| *e += 1).or_insert(1);
    }

    let mut hash_vec: Vec<(&u64, &u64)> = map.iter().collect();
    hash_vec.sort_by(|a, b| b.1.cmp(a.1));

    println!(
        "Three top values multiplied: {}",
        *hash_vec[0].0 * *hash_vec[1].0 * *hash_vec[2].0
    );

    let len = hash_vec.len();
    println!(
        "Bottom three values multiplied: {}",
        *hash_vec[len - 1].0 * *hash_vec[len - 2].0 * *hash_vec[len - 3].0
    );

    Ok(())
}
