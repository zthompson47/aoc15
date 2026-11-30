fn main() {
    const INPUT: &str = "1113122113";
    println!("Part 1: {}", look_and_say(INPUT, 40).len());
    println!("Part 2: {}", look_and_say(INPUT, 50).len());
}

fn look_and_say(input: &str, rounds: usize) -> String {
    let mut result = String::from(input);

    for _ in 0..rounds {
        let mut chars = result.chars();
        let mut next: Vec<(usize, char)> = Vec::from([(1, chars.next().unwrap())]);

        // Count instances of each repeated character
        for c in chars {
            let cur = next.last_mut().unwrap();
            if c == cur.1 {
                cur.0 += 1;
            } else {
                next.push((1, c));
            }
        }

        // Build output string
        result.clear();
        for x in next {
            result.push_str(&x.0.to_string());
            result.push(x.1);
        }
    }

    result
}
