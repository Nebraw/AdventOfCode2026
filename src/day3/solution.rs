use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn build_forest(line: String, matrix: &mut Vec<Vec<usize>>) {
    let mut row = Vec::new();
    for i in 0..line.len() {
        let c = line.chars().nth(i).unwrap();
        if c == '#'{
            row.push(1);
        } else {
            row.push(0);
        }
    }
    matrix.push(row);
}


fn is_tree(x: isize, y: isize, matrix: &Vec<Vec<usize>>) -> bool {
    let n = matrix.len() as isize;
    x >= 0 && y >= 0 && x < n && y < n && matrix[x as usize][y as usize] == 1
}

fn compute_square(i: usize, j: usize, matrix: &Vec<Vec<usize>>) -> usize {
    let n = matrix.len() as isize;
    let (i, j) = (i as isize, j as isize);
    let mut nb_square = 0;
    for k in 1..n {
        if k + j >= n || k + i >= n {
            break;
        }
        if is_tree(i, j + k, matrix)
                && is_tree(i + k, j, matrix)
                && is_tree(i + k, j + k, matrix)
            {
                nb_square += 1;
            }
    }
    
    return nb_square
}

fn compute_rotated_square(i: usize, j: usize, matrix: &Vec<Vec<usize>>) -> usize {
    let n = matrix.len() as isize;
    let (i, j) = (i as isize, j as isize);
    let mut nb_square = 0;
    for k in 0..n {
        for l in 1..n {
            //v_y = k, v_x = l
            if is_tree(i + k, j + l, matrix)
                && is_tree(i + k - l, j + l + k, matrix)
                && is_tree(i - l, j + k, matrix)
            {
                nb_square += 1;
            }
        }
    }
    return nb_square
}

fn part2(matrix: Vec<Vec<usize>>) {
    let n = matrix.len();
    let mut nbsquare: usize = 0;
    for i in 0..n {
        for j in 0..n {
            if matrix[i][j] == 1 {
                nbsquare += compute_rotated_square(i, j, &matrix);
            }
        }
    } 
    println!("number of square in the matrix: {}", nbsquare);
}

//Compute square in the matrix
fn part1(matrix: &Vec<Vec<usize>>) {
    let n = matrix.len();
    let mut nbsquare: usize = 0;
    for i in 0..n {
        for j in 0..n {
            if matrix[i][j] == 1 {
                nbsquare += compute_square(i, j, &matrix);
            }
        }
    } 
    println!("number of square in the matrix: {}", nbsquare);
}

pub fn execute() {
    let mut matrix: Vec<Vec<usize>> = Vec::new();
    if let Ok(lines) = read_lines("./src/day3/day3.txt") {
        for line in lines.map_while(Result::ok) {
            build_forest(line, &mut matrix);
        }
    }
    println!("matrix done");
    part1(&matrix);
    part2(matrix);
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
