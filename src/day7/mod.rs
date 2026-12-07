use std::{
    collections::HashMap,
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

type Pos = (i64, i64);

trait Node: std::fmt::Debug {
    fn value(&self, nodes: &HashMap<String, Box<dyn Node>>) -> Pos;
}

#[derive(Debug)]
struct Coordinate {
    value: Pos,
}

#[derive(Debug)]
struct Relative {
    offset: Pos,
    from: String,
}
#[derive(Debug)]
struct Between {
    start: String,
    stop: String,
}

impl Node for Coordinate {
    fn value(&self, _: &HashMap<String, Box<dyn Node>>) -> Pos {
        self.value
    }
}

impl Node for Relative {
    fn value(&self, nodes: &HashMap<String, Box<dyn Node>>) -> Pos {
        let (x, y) = nodes[&self.from].value(nodes);
        (x + self.offset.0, y + self.offset.1)
    }
}

impl Node for Between {
    fn value(&self, nodes: &HashMap<String, Box<dyn Node>>) -> Pos {
        let (x1, y1) = nodes[&self.start].value(nodes);
        let (x2, y2) = nodes[&self.stop].value(nodes);
        ((x1 + x2) / 2, (y1 + y2) / 2)
    }
}

pub fn exercise() {
    let temp = read_input();
}

fn read_input() -> Result<(), Box<dyn Error>> {
    let file = File::open("src/day7/input.txt")?;
    let reader = BufReader::new(file);
    for line in reader.lines() {
        let line = line?;
        let split_str = line.split_once("is").unwrap();
        let prefix = split_str.0;

        let suffix = create_suffix(split_str.1);
        println!("{:?}", suffix);
    }
    Ok(())
}

fn create_suffix(input: &str) -> Box<dyn Node> {
    let input_no_whitespace = input.trim();
    if input.contains("between") {
        return Box::new(Between {
            start: "0".to_string(),
            stop: "stop".to_string(),
        });
        todo!();
    }
    if input.contains("from") {
        let (offset, from) = input_no_whitespace.split_once("from").unwrap();
        let cleaned: String = offset
            .chars()
            .filter(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | ','))
            .collect();
        let (a, b) = cleaned.split_once(',').unwrap();
        println!("in from a: {},  b:{}", a, b);
        let (a, b) = (a.parse::<i64>().unwrap(), b.parse::<i64>().unwrap());
        println!("{:?}, {:?}", a, b);
        return Box::new(Relative {
            offset: (0, 0),
            from: "0".to_string(),
        });
        todo!();
    }

    let values = input_no_whitespace
        .trim_start_matches("at ")
        .split_once(',')
        .unwrap();
    Box::new(Coordinate {
        value: (
            values.0.parse::<i64>().unwrap(),
            values.1.parse::<i64>().unwrap(),
        ),
    })
}
