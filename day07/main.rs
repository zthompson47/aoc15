use std::collections::HashMap;

fn main() {
    let mut cache = HashMap::<&'static str, u16>::new();
    let part1 = solve_for("a", &wires(), &mut cache, 0);
    println!("Part 1: {part1}");

    let mut wires = wires();
    wires.insert("b", Gate::Value(part1));
    cache.clear();
    let part2 = solve_for("a", &wires, &mut cache,0 );
    println!("Part 2: {part2}");
}

fn wires() -> HashMap<&'static str, Gate> {
    include_str!("input.txt")
        .lines()
        .fold(HashMap::new(), |mut wires, line| {
            let (gate, wire_name) = line.split_once(" -> ").unwrap();
            let parts: Vec<&str> = gate.split(" ").collect();
            let gate = if parts.len() == 1 {
                if let Ok(number) = parts[0].parse::<u16>() {
                    Gate::Value(number)
                } else {
                    Gate::Wire(parts[0])
                }
            } else if parts.len() == 2 {
                Gate::Not(parts[1])
            } else {
                match parts[1] {
                    "AND" => Gate::And(parts[0], parts[2]),
                    "OR" => Gate::Or(parts[0], parts[2]),
                    "LSHIFT" => Gate::LShift(parts[0], parts[2].parse::<u16>().unwrap()),
                    "RSHIFT" => Gate::RShift(parts[0], parts[2].parse::<u16>().unwrap()),
                    _ => unreachable!(),
                }
            };
            wires.insert(wire_name, gate);
            wires
        })
}

#[allow(clippy::only_used_in_recursion)]
fn solve_for(
    wire_name: &'static str,
    circuit: &HashMap<&str, Gate>,
    cache: &mut HashMap<&'static str, u16>,
    mut depth: usize,
) -> u16 {
    depth += 1;
    //println!("{depth}");
    if let Some(number) = cache.get(wire_name) {
        return *number;
    }

    // Gate inputs are sometimes just raw numbers, not wire names
    if let Ok(number) = wire_name.parse::<u16>() {
        return number;
    }

    let gate = circuit[wire_name];
    let result = match gate {
        Gate::Value(number) => number,
        Gate::Wire(name) => solve_for(name, circuit, cache, depth),
        Gate::And(a, b) => solve_for(a, circuit, cache, depth) & solve_for(b, circuit, cache, depth),
        Gate::Or(a, b) => solve_for(a, circuit, cache, depth) | solve_for(b, circuit, cache, depth),
        Gate::LShift(name, steps) => solve_for(name, circuit, cache, depth) << steps,
        Gate::RShift(name, steps) => solve_for(name, circuit, cache, depth) >> steps,
        Gate::Not(name) => !solve_for(name, circuit, cache, depth),
    };
    cache.insert(wire_name, result);
    result
}

#[derive(Debug, Copy, Clone)]
enum Gate {
    Value(u16),
    Wire(&'static str),
    And(&'static str, &'static str),
    Or(&'static str, &'static str),
    LShift(&'static str, u16),
    RShift(&'static str, u16),
    Not(&'static str),
}
