use std::collections::HashSet;

enum ButtonType {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace { from: u64, to: u64 },
    Oct,
    Bksp,
}

struct Button {
    button_type: ButtonType,
}

impl Button {
    fn new(button_type: ButtonType) -> Self {
        Self { button_type }
    }
    fn click(&self, display: &mut String) {
        match self.button_type {
            ButtonType::Append(value) => {
                if display == "0" {
                    display.clear();
                }
                display.push_str(&value.to_string());
            }
            ButtonType::Multiply(value) => {
                let mut display_int: u64 = display.parse().unwrap_or_default();
                display_int *= value;
                display.clear();
                *display = display_int.to_string();
            }
            ButtonType::Divide(value) => {
                let mut display_int: u64 = display.parse().unwrap_or_default();
                display_int /= value;
                display.clear();
                *display = display_int.to_string();
            }
            ButtonType::Replace { from, to } => {
                *display = display.replace(&from.to_string(), &to.to_string());
            }
            ButtonType::Oct => {
                let n: u64 = display.parse().unwrap_or_default();
                *display = format!("{:o}", n);
            }
            ButtonType::Bksp => {
                display.pop();
                if display.is_empty() {
                    display.push('0');
                }
            }
        }
    }
}

pub fn exercise() {
    let buttons: Vec<Button> = vec![
        Button::new(ButtonType::Oct),
        Button::new(ButtonType::Replace { from: 1, to: 9 }),
        Button::new(ButtonType::Append(9)),
        Button::new(ButtonType::Divide(3)),
        Button::new(ButtonType::Replace { from: 0, to: 5 }),
        Button::new(ButtonType::Multiply(9)),
        Button::new(ButtonType::Bksp),
        Button::new(ButtonType::Multiply(7)),
        Button::new(ButtonType::Append(4)),
    ];

    let part_one_tot = part_one(&buttons);
    let part_two_tot = part_two(&buttons);

    println!(
        "Day 5 part 1: {}\nDay 5 part 2: {}",
        part_one_tot, part_two_tot
    );
}

fn part_one(buttons: &[Button]) -> u64 {
    let mut res: HashSet<String> = HashSet::new();
    n_recursive_clicks("0", 3, buttons, &mut res);
    res.iter().map(|s| s.parse::<u64>().unwrap()).sum()
}

fn part_two(buttons: &[Button]) -> u64 {
    let mut res: HashSet<String> = HashSet::new();
    let mut visited: HashSet<String> = HashSet::new();
    len_recursive_clicks("0", buttons, &mut res, &mut visited);
    res.iter().map(|s| s.parse::<u64>().unwrap()).sum()
}

fn n_recursive_clicks(
    display: &str,
    clicks_remaining: u64,
    buttons: &[Button],
    res: &mut HashSet<String>,
) {
    if clicks_remaining == 0 {
        res.insert(display.to_string());
    } else {
        for b in buttons {
            let mut display_this_iter = display.to_string();
            b.click(&mut display_this_iter);
            n_recursive_clicks(&display_this_iter, clicks_remaining - 1, buttons, res);
        }
    }
}

fn len_recursive_clicks(
    display: &str,
    buttons: &[Button],
    res: &mut HashSet<String>,
    visited: &mut HashSet<String>,
) {
    if !visited.insert(display.to_string()) {
        return;
    }

    res.insert(display.to_string());
    for b in buttons {
        let mut display_this_iter = display.to_string();
        b.click(&mut display_this_iter);

        if display_this_iter.len() > 4 {
            continue;
        }
        len_recursive_clicks(&display_this_iter, buttons, res, visited);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_append_button() {
        let append_button = Button::new(ButtonType::Append(3));
        let mut val = "0".to_string();
        append_button.click(&mut val);
        assert_eq!(val, "3");
        append_button.click(&mut val);
        assert_eq!(val, "33");
    }

    #[test]
    fn test_multiply_button() {
        let multiply_button = Button::new(ButtonType::Multiply(11));
        let mut val = "0".to_string();
        multiply_button.click(&mut val);
        assert_eq!(val, "0");
        val = "123".to_string();
        multiply_button.click(&mut val);
        assert_eq!(val, "1353");
    }

    #[test]
    fn test_divide_button() {
        let divide_button = Button::new(ButtonType::Divide(7));
        let mut initial_value = "118".to_string();
        divide_button.click(&mut initial_value);
        assert_eq!(initial_value, "16");
        divide_button.click(&mut initial_value);
        assert_eq!(initial_value, "2");
    }

    #[test]
    fn test_replace_button() {
        let replace_button_one = Button::new(ButtonType::Replace { from: 1, to: 8 });
        let replace_button_two = Button::new(ButtonType::Replace { from: 0, to: 8 });
        let mut display_value = "101".to_string();
        replace_button_one.click(&mut display_value);
        assert_eq!(display_value, "808");
        display_value = "0".to_string();
        replace_button_two.click(&mut display_value);
        assert_eq!(display_value, "8");
    }

    #[test]
    fn test_oct_button() {
        let oct_button = Button::new(ButtonType::Oct);
        let mut display_value = "123".to_string();
        oct_button.click(&mut display_value);
        assert_eq!(display_value, "173");
        oct_button.click(&mut display_value);
        assert_eq!(display_value, "255");
    }

    #[test]
    fn test_bksp_button() {
        let bksp_button = Button::new(ButtonType::Bksp);
        let mut display_value = "26".to_string();
        bksp_button.click(&mut display_value);
        assert_eq!(display_value, "2");
        bksp_button.click(&mut display_value);
        assert_eq!(display_value, "0");
    }
    #[test]
    fn test_part_one() {
        let buttons: Vec<Button> = vec![
            Button::new(ButtonType::Append(9)),
            Button::new(ButtonType::Multiply(9)),
            Button::new(ButtonType::Divide(2)),
            Button::new(ButtonType::Replace { from: 1, to: 9 }),
            Button::new(ButtonType::Oct),
            Button::new(ButtonType::Bksp),
        ];
        let mut res: HashSet<String> = HashSet::new();
        n_recursive_clicks("0", 3, &buttons, &mut res);
        let total: u64 = res.iter().map(|s| s.parse::<u64>().unwrap()).sum();
        assert_eq!(total, 4268)
    }

    #[test]
    fn test_part_two() {
        let buttons: Vec<Button> = vec![
            Button::new(ButtonType::Append(9)),
            Button::new(ButtonType::Multiply(9)),
            Button::new(ButtonType::Divide(2)),
            Button::new(ButtonType::Replace { from: 1, to: 9 }),
            Button::new(ButtonType::Oct),
            Button::new(ButtonType::Bksp),
        ];
        let mut res: HashSet<String> = HashSet::new();
        let mut visited: HashSet<String> = HashSet::new();
        len_recursive_clicks("0", &buttons, &mut res, &mut visited);
        let total: u64 = res.iter().map(|s| s.parse::<u64>().unwrap()).sum();
        assert_eq!(total, 35332647);
    }
}
