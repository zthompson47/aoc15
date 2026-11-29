fn main() {
    let (string, memory) =
        include_str!("input.txt")
            .lines()
            .fold((0, 0), |(string, memory), line| {
                // Subtract outer quotes
                let mut memory_len = line.len() - 2;

                let mut chars = line.chars();
                while let Some(c) = chars.next() {
                    if c == '\\' {
                        let nxt = chars.next().unwrap();
                        if ['\\', '"'].contains(&nxt) {
                            memory_len -= 1;
                        } else if nxt == 'x' {
                            memory_len -= 3;
                            chars.next();
                            chars.next();
                        } else {
                            unreachable!();
                        }
                    }
                }

                (string + line.len(), memory + memory_len)
            });
    println!("Part 1: {}", string - memory);

    let (encoded, original) =
        include_str!("input.txt")
            .lines()
            .fold((0, 0), |(encoded, original), line| {
                // Escape outer quotes
                let mut extra_len = line.len() + 2;

                for c in line.chars() {
                    if ['\\', '"'].contains(&c) {
                        extra_len += 1;
                    }
                }

                (encoded + extra_len, original + line.len())
            });
    println!("Part 2: {}", encoded - original);
}
