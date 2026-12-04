use std::io;

#[path = "../utils/file_reader.rs"]
pub mod utils;

static FILE_PATH: &str = "inputs/data.txt";

fn main() -> io::Result<()> {
    let grid = utils::read_as_char_grid(FILE_PATH)?;
    let height = grid.len();
    let width = grid.first().map_or(0, |row| row.len());
    let mut tree_formations = 0usize;

    for span in 1..height.min(width) {
        for vertical in 0..span {
            let horizontal = span - vertical;

            for y in 0..height - span {
                for x in vertical..width - horizontal {
                    if is_tree_formation(&grid, (x, y), (horizontal, vertical)) {
                        tree_formations += 1;
                    }
                }
            }
        }
    }

    println!("Tree formations: {}", tree_formations);

    Ok(())
}

pub fn is_tree_formation(grid: &[Vec<char>], position: (usize, usize), side: (usize, usize), ) -> bool {
    let (x, y) = position;
    let (horizontal, vertical) = side;

    let top_coordinate = position;
    let below_coordinate = (x - vertical, y + horizontal);
    let right_coordinate = (x + horizontal, y + vertical);
    let below_right_coordinate = (x + horizontal - vertical, y + horizontal + vertical);

    [
        top_coordinate,
        below_coordinate,
        right_coordinate,
        below_right_coordinate,
    ]
    .iter()
    .all(|&(x, y)| grid[y][x] == '#')
}
