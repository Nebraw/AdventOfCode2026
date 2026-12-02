use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

const PATTERN: &str = "roygbv";

fn matrix_distance() -> [[usize; 6]; 6] {
    let mut matrix = [[0usize; 6]; 6];
    for i in 0..6 {
        for j in 0..6 {
            if i == j {
                matrix[i][j] = 6;
            } else {
                matrix[i][j] = (j + 6 - i) % 6
            }
        }
    }
    return matrix;
}

fn idx(c: char) -> usize {
    PATTERN.find(c).expect("couleur inconnue")
}

fn part1(line: &str, matrix: [[usize; 6]; 6]) {
    let mut current = idx('r');
    let mut total = 0;
    for c in line.chars() {
        let next = idx(c);
        total += matrix[current][next];
        current = next;
    }
    println!("Total distance: {}", total);
}

fn part2(line: &str, matrix: [[usize; 6]; 6]) {
    let mut counts = [0usize; 6];
    for c in line.chars() {
        counts[idx(c)] += 1;
    }
    let mut current = idx('r');
    let mut total = 0;
    let mut next = current;
    for _ in line.chars() {
        if counts[current] == 0 {
            next = usize::MAX;
            for j in 0..6 {
                if counts[j] == 0 {
                    continue;
                }
                if next == usize::MAX || matrix[current][j] > matrix[current][next] {
                    next = j;
                }
            }
        }
        counts[next] -= 1;
        total += matrix[current][next];
        current = next;
    }
    println!("Total distance: {}", total);
}

pub fn execute() {
    let matrix = matrix_distance();
    if let Ok(lines) = read_lines("./src/day2/day2.txt") {
        for line in lines.map_while(Result::ok) {
            part1(&line, matrix);
            part2(&line, matrix);
        }
    }
}

// The output is wrapped in a Result to allow matching on errors.
// Returns an Iterator to the Reader of the lines of the file.
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
