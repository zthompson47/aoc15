fn main() {
    const PASSWORD: &str = "hepxcrrq";

    let mut pw = String::from(PASSWORD);
    while !check_password(&pw) {
        pw = increment_password(&pw);
    }
    println!("Part 1: {pw}");

    pw = increment_password(&pw);
    while !check_password(&pw) {
        pw = increment_password(&pw);
    }
    println!("Part 2: {pw}");
}

const ALPHABET: &str = "abcdefghijklmnopqrstuvwxyz";

fn increment_password(password: &str) -> String {
    let mut pw = password.chars().collect::<Vec<_>>();
    let mut inc = true;
    for mut i in 1..=pw.len() {
        i = pw.len() - i;
        if inc {
            inc = false;
            let c_idx = ALPHABET.find(pw[i]).unwrap();
            if c_idx == ALPHABET.len() - 1 {
                pw[i] = 'a';
                inc = true;
            } else {
                pw[i] = ALPHABET
                    .get(c_idx + 1..c_idx + 2)
                    .unwrap()
                    .chars()
                    .collect::<Vec<_>>()[0];
            }
        }
    }
    pw.iter().collect::<String>()
}

fn check_password(password: &str) -> bool {
    let password = password.chars().collect::<Vec<_>>();

    if password.contains(&'i') || password.contains(&'o') || password.contains(&'l') {
        return false;
    }

    let mut pw = password.iter();
    let mut zero = pw.next().unwrap();
    let mut one = pw.next().unwrap();
    let (mut pairs, mut first_pair, first_char) = if zero == one {
        (1, Some(1), Some(zero))
    } else {
        (0, None, None)
    };
    let mut straight = false;
    for (i, two) in pw.enumerate() {
        if one == two
            && (first_pair.is_none() || i > first_pair.unwrap() + 1)
            && (first_char.is_none() || first_char.unwrap() != two)
        {
            pairs += 1;
            first_pair = Some(i);
        }
        straight = straight || letters_in_straight(*zero, *one, *two);
        zero = one;
        one = two;
    }

    pairs >= 2 && straight
}

fn letters_in_straight(a: char, b: char, c: char) -> bool {
    let a = ALPHABET.find(a).unwrap();
    let b = ALPHABET.find(b).unwrap();
    let c = ALPHABET.find(c).unwrap();
    a + 1 == b && b + 1 == c
}

#[test]
fn test_check_password() {
    assert!(!check_password("hijklmmn"));
    assert!(!check_password("hepxcrrq"));
    assert!(!check_password("aapqraaq"));
    assert!(!check_password("hepxxxyz"));

    assert!(check_password("abcdffaa"));
    assert!(check_password("ghjaabcc"));
}
