use std::fs::{self, File};
use std::io::{self, BufRead, BufReader};
use std::path::Path;

pub fn read_file(path: impl AsRef<Path>) -> io::Result<String> {
    fs::read_to_string(path)
}

pub fn read_as_int_list(path: impl AsRef<Path>) -> io::Result<Vec<i32>> {
    let contents = read_file(path)?;

    contents
        .split_whitespace()
        .map(|value| {
            value.parse::<i32>().map_err(|error| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("invalid integer {value:?}: {error}"),
                )
            })
        })
        .collect()
}

pub fn read_as_char_list(path: impl AsRef<Path>) -> io::Result<Vec<char>> {
    let contents = read_file(path)?;
    Ok(contents.chars().collect())
}

pub fn read_as_char_grid(path: impl AsRef<Path>) -> io::Result<Vec<Vec<char>>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut grid = Vec::new();

    for line in reader.lines() {
        grid.push(line?.chars().collect());
    }

    Ok(grid)
}
