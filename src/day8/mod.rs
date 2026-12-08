pub fn exercise() {
    let init_seed = "qkftmdcw";
    let password_start = 1485;
    let length = 16;
    let new_seed = extend_seed(init_seed, password_start + length);

    let password = generate_password(&new_seed, password_start, length);

    println!("{}", password)
}

fn extend_seed(seed_init: &str, required_len: usize) -> String {
    let mut extended = seed_init.to_string();
    let mut n: usize = 0;
    let mut n_letters = 1;
    loop {
        if extended.len() >= required_len {
            break;
        }

        let new_str: String = extended[n..n + n_letters].chars().rev().collect();
        extended.push_str(&new_str);
        n += 1;
        n_letters += 1;
    }

    extended
}

fn generate_password(seed: &str, start: usize, length: usize) -> String {
    seed[start - 1..start + length - 1].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extend_seed() {
        let initial_seed = "abcde";

        let req_len = 60 + 8;
        let extended = extend_seed(initial_seed, req_len);
        assert_eq!(
            extended,
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
        );
    }

    #[test]
    fn test_generate_password() {
        let seed = "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc";
        let password = generate_password(seed, 60, 8);
        assert_eq!(password, "dceacbed");
    }
}
