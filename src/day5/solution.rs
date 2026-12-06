use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

enum Button {
    Append(u64),             // [A]
    Multiply(u64),           // [*A]
    Divide(u64),             // [/A]
    Replace(String, String), // [A->B]
    Oct,                     // [oct]
    Backspace,               // [bksp]
}

fn parse_button(text: &str) -> Button {
    // "[*9]" -> "*9"
    let inner = text
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .unwrap_or_else(|| panic!("malformed button: {text}"));

    if inner == "oct" {
        Button::Oct
    } else if inner == "bksp" {
        Button::Backspace
    } else if let Some(rest) = inner.strip_prefix('*') {
        Button::Multiply(rest.parse().unwrap())
    } else if let Some(rest) = inner.strip_prefix('/') {
        Button::Divide(rest.parse().unwrap())
    } else if let Some((from, to)) = inner.split_once("->") {
        Button::Replace(from.to_string(), to.to_string())
    } else {
        Button::Append(inner.parse().unwrap())
    }
}

fn parse_line(line: &str) -> Vec<Button> {
    line.split_whitespace().map(parse_button).collect()
}

fn append(a:u64, b:u64) -> u64{
    return b * 10 + a; 
}

fn multiply(a:u64, b:u64) -> u64{
    return b * a; 
}

fn divide(a:u64, b:u64) -> u64{
    return b / a; 
}

fn replace(from: &str, to: &str, value: u64) -> u64 {
    value.to_string()
         .replace(from, to)
         .parse()
         .unwrap()
}

fn octal(mut value: u64) -> u64 {
    let (mut total, mut p) = (0, 1);
    while value > 0 {
        total += value % 8 * p;
        value /= 8;
        p *= 10;
    }                
    return total
}

fn backspace(value:u64) -> u64{
    return value / 10;
}

fn apply(button: &Button, value: u64) -> u64 {
    match button {
        Button::Append(a) => append(*a, value),
        Button::Multiply(a) => multiply(*a, value),
        Button::Divide(a) => divide(*a, value),
        Button::Replace(from, to) => replace(from, to, value),
        Button::Oct => octal(value),
        Button::Backspace => backspace(value),
    }
}

fn explore(buttons: &[Button], value: u64, presses_left: usize, seen: &mut HashSet<u64>) {
    seen.insert(value);
    if presses_left == 0 {
        return;
    }
    for button in buttons {
        explore(buttons, apply(button, value), presses_left - 1, seen);
    }
}

fn part1(buttons: &[Button]) -> u64 {
    let mut seen = HashSet::new();
    explore(buttons, 0, 3, &mut seen);
    seen.iter().sum()
}

const MAX_DISPLAY: u64 = 9999;
fn apply_capped(button: &Button, value: u64) -> u64 {
    let next = apply(button, value);
    if next > MAX_DISPLAY { value } else { next }
}

fn part2(buttons: &[Button]) -> u64 {
    let mut seen = HashSet::from([0]);
    let mut to_visit = vec![0];

    while let Some(value) = to_visit.pop() {
        for button in buttons {
            let next = apply_capped(button, value);
            if seen.insert(next) {
                to_visit.push(next);
            }
        }
    }
    seen.iter().sum()
}

pub fn solve() {
    let mut buttons: Vec<Button> = Vec::new();
    if let Ok(lines) = read_lines("./src/day5/day5.txt") {
        for line in lines.map_while(Result::ok) {
            buttons.extend(parse_line(&line));
        }
    }
    println!("Part 1: {}", part1(&buttons));
    println!("Part 2: {}", part2(&buttons));
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
