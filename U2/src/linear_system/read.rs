//

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::{fs, io};

pub fn handle_bs(bs_path: PathBuf, n: usize) -> Vec<f64> {
    let opt_bs_content = fs::read_to_string(&bs_path);
    match opt_bs_content {
        Ok(content) => extract_sbs(&content),
        Err(err) => match err.kind() {
            ErrorKind::NotFound => create_and_get_bs(bs_path, n),
            _ => panic!("problem with bs o bs_path: {bs_path:?} \n"),
        },
    }
}

pub fn create_and_get_bs(bs_path: PathBuf, n: usize) -> Vec<f64> {
    let random_numbers: Vec<i32> = (0..n).map(|_| rand::random_range(1..=100)).collect();

    let bs_content: String = random_numbers.iter().map(|x| format!("{x}\n")).collect();
    fs::write(bs_path, bs_content).unwrap();

    random_numbers.iter().map(|x| *x as f64).collect()
}

pub fn extract_sbs(input: &str) -> Vec<f64> {
    input.lines().map(|s| s.parse::<f64>().unwrap()).collect()
}

// where "sas" stands for system 'as
// commented here in order to make it faster
pub fn extract_sas(input: &str) -> Vec<Vec<f64>> {
    let mut lines = input.lines();
    //input.split('\n');
    let banner = lines.next().unwrap().to_lowercase();
    let is_symmetric = banner.contains("symmetric") && !banner.contains("skew");
    //lines.next().unwrap().trim().contains("symmetric");
    let mut lines = lines.filter(|l| !l.starts_with('%'));
    let n = parse_header(lines.next().unwrap());
    // parse_header(lines.next().unwrap());
    let mut matrix = vec![vec![0.;n];n];
    // let mut matrix = SquareMatrix::new(n);

    for line in lines {
        // checker in order to not stop reading on blank line
        if line.trim().is_empty() {continue;}

        let mut tokens = line.trim().split_ascii_whitespace();
        let Some(row) = tokens.next().and_then(|s| s.parse::<usize>().ok()) else {
            break;
        };
        let col = tokens.next().unwrap().parse::<usize>().unwrap();

        // avoiding underflow for cols and lines
        if row == 0 || col == 0 || row > n || col > n { continue;}

        let val = match tokens.next() {
            Some(val_str) => val_str.parse::<f64>().unwrap(),
            None => 1.0,
        };

        let i = row - 1;
        let j = col - 1;
        matrix[i][j] = val;
        if is_symmetric {
            matrix[j][i] = val
        }
    }

    matrix
}

fn parse_header(header: &str) -> usize {
    let mut parts = header
        .split_whitespace()
        .map(|s| s.parse::<usize>().unwrap());

    let rows = parts.next().unwrap();
    let cols = parts.next().unwrap();

    assert_eq!(rows, cols);
    rows
}
