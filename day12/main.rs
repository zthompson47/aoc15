use std::ops::RangeInclusive;

fn main() {
    let input = include_str!("input.txt");
    println!("Part 1: {}", sum(input));

    let mut idx = 0;
    let mut open_braces = Vec::<HasRed>::new();
    let mut to_delete = Vec::<RangeInclusive<usize>>::new();

    // Find sets of open/close braces containing an unnested "red"
    while let Some(mut token_idx) = input[idx..].find(|x| ['{', ':', '}'].contains(&x)) {
        token_idx += idx;
        match &input[token_idx..token_idx + 1] {
            "{" => {
                open_braces.push(HasRed::No(token_idx));
            }
            "}" => {
                let opening = open_braces.pop().unwrap();
                if let HasRed::Yes(start_idx) = opening {
                    to_delete.push(start_idx..=token_idx);
                }
            }
            ":" => {
                if input.len() >= token_idx + 6
                    && &input[token_idx..token_idx + 6] == ":\"red\""
                    && let HasRed::No(idx) = open_braces.last().unwrap()
                {
                    *open_braces.last_mut().unwrap() = HasRed::Yes(*idx);
                }
            }
            _ => {}
        }
        idx = token_idx + 1;
    }

    let mut input = String::from(input);
    for r in to_delete.into_iter() {
        input.replace_range(*r.start()..=*r.end(), &spaces(r.count()));
    }

    println!("Part 2: {}", sum(&input));
}

fn spaces(n: usize) -> String {
    let mut s = String::new();
    for _ in 0..n {
        s.push(' ');
    }
    s
}

#[derive(Debug)]
enum HasRed {
    Yes(usize),
    No(usize),
}

fn sum(input: &str) -> i32 {
    input
        .split(|x: char| !x.is_numeric() && x != '-')
        .filter(|x| !x.is_empty())
        .map(|x| x.parse::<i32>().unwrap())
        .sum()
}
