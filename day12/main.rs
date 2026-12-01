use std::ops::RangeInclusive;

fn main() {
    let input = include_str!("input.txt");
    println!("Part 1: {}", sum(input));

    let mut idx = 0;
    let mut openings = Vec::<HasRed>::new();
    let mut to_delete = Vec::<RangeInclusive<usize>>::new();
    while let Some(mut token) = input[idx..].find(|x| ['{', ':', '}'].contains(&x)) {
        token += idx;
        println!(
            "==>> token: {token}, idx: {idx} token: {}",
            &input[token..token + 1]
        );
        match &input[token..token + 1] {
            "{" => {
                println!("got {{");
                openings.push(HasRed::No(token));
            }
            "}" => {
                println!("got }}");
                let opening = openings.pop().unwrap();
                if let HasRed::Yes(start_idx) = opening {
                    to_delete.push(start_idx..=token);
                }
            }
            ":" => {
                println!("got :");
                if input.len() > token + 5 {
                    println!("------> {}", &input[token..token + 6]);
                    if &input[token..token + 6] == ":\"red\"" {
                        if let HasRed::No(idx) = openings.last().unwrap() {
                            *openings.last_mut().unwrap() = HasRed::Yes(*idx);
                        }
                    }
                }
            }
            _ => {}
        }
        println!("{openings:?}");
        idx = token + 1;
    }
    println!("{to_delete:?}");
    let mut input = String::from(input);
    to_delete.reverse();
    for r in to_delete.into_iter() {
        input.replace_range(r.clone().start()..r.clone().end(), &spaces(r.count()));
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
