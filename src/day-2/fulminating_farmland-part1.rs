use std::io;

#[path = "../utils/file_reader.rs"]
pub mod utils;

static FILE_PATH: &str = "inputs/data.txt"; // obbvb | roygbv | vbgyor | vvvvvv
static ROAD: [char; 12] = ['r', 'o', 'y', 'g', 'b', 'v', 'r', 'o', 'y', 'g', 'b', 'v'];

fn main() -> io::Result<()> {
    let instructions = utils::read_as_char_list(FILE_PATH)?;

    let mut counter = 0;
    let mut searched_index = None;
    let mut previous_index = 0;
    for &instruction in &instructions {

        let starting_index = (searched_index.unwrap_or(0) + previous_index) % 6;

        searched_index = find_position_in_road(starting_index, instruction);
        previous_index = starting_index;

        counter += searched_index.unwrap_or(0);

        println!(
            "{instruction}: starting_index={starting_index},
            searched_index={searched_index:?},
            counter={counter}
            "
        );
    }

    println!("Final Counter: {counter}");
    Ok(())
}

pub fn find_position_in_road(starting_index: usize, instruction: char,) -> Option<usize> {
    ROAD.iter()
        .skip(starting_index)
        .skip(1)
        .position(|&character| character == instruction)
        .map(|offset| offset + 1)
}
