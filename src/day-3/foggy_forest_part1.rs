use std::io;

#[path = "../utils/file_reader.rs"]
pub mod utils;

static FILE_PATH: &str = "inputs/data.txt";

fn main() -> io::Result<()> {
    let grid = utils::read_as_char_grid(FILE_PATH)?;
    let mut tree_formations = 0;

    for distance in 1..grid.len() {
        for y in 0..grid.len() - distance {
            for x in 0..grid[y].len().saturating_sub(distance) {
                if is_tree_formation(&grid, (x, y), distance) {
                    tree_formations += 1;
                }
            }
        }
    }

    println!("Tree formations: {}", tree_formations);

    Ok(())
}

pub fn is_tree_formation(grid: &[Vec<char>], position: (usize, usize), distance: usize) -> bool {
    let (x, y) = position;

    let top_coordinate = position;
    let below_coordinate = (x, y + distance);
    let right_coordinate = (x + distance, y);
    let below_right_coordinate = (x + distance, y + distance);

    [
        top_coordinate,
        below_coordinate,
        right_coordinate,
        below_right_coordinate,
    ]
    .iter()
    .all(|&(x, y)| grid[y][x] == '#')
}
