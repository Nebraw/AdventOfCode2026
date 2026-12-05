use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn build_pattern(line: &[u8], k:usize)-> bool{
    let mut pattern: Vec<u8> = vec![b'?'; k];

    for i in 0..line.len() {

        if pattern[i%k]==b'?'
        {
            pattern[i%k] = line[i];
        }
        if line[i] != b'?'  && line[i] != pattern[i%k] {
            return false;
        }
    }
    return true;
}


//Compute square in the matrix
fn min_instructions(line:&[u8]) -> usize {
    let n = line.len();
    for k in 1..n
    {
        if build_pattern(&line, k){
            return k;
        }
    } 
    return line.len();
}

pub fn solve() {
    let mut res: usize = 0;
    let mut lines: Vec<String> = Vec::new();
    if let Ok(file_lines) = read_lines("./src/day4/day4.txt") {
        for line in file_lines.map_while(Result::ok) {
           lines.push(line);
        }
    }

     let part1: usize = lines
        .iter()
        .map(|l| min_instructions(l.as_bytes()))
        .sum();
    println!("{}", part1);
    let barcode: String = lines.concat();
    let part2 = min_instructions(barcode.as_bytes());
    println!("{}", part2);
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
