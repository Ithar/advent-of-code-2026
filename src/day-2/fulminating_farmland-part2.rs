use std::collections::HashMap;
use std::io;

#[path = "../utils/file_reader.rs"]
pub mod utils;

static FILE_PATH: &str = "inputs/data.txt"; // rybryb(32) |vrvbvg(33) | groovyyoyo(55) | roygbvroygbvroygbv(103)
static ROAD: [char; 12] = ['r', 'o', 'y', 'g', 'b', 'v', 'r', 'o', 'y', 'g', 'b', 'v'];

fn main() -> io::Result<()> {
    let instructions = utils::read_as_char_list(FILE_PATH)?;

    let instructions = rearrange_instructions(&instructions);

    let mut counter = 0;
    let mut searched_index = None;
    let mut previous_index = 0;
    for &instruction in &instructions {

        let starting_index = (searched_index.unwrap_or(0) + previous_index) % 6;

        searched_index = find_position_in_road(starting_index, instruction);
        previous_index = starting_index;

        counter += searched_index.unwrap_or(0);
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

pub fn rearrange_instructions(instructions: &[char]) -> Vec<char> {

    let mut instructions_hash: HashMap<char, usize> = HashMap::new();

    for &instruction in instructions {
        if let Some(count) = instructions_hash.get_mut(&instruction) {
            *count += 1;
        } else {
            instructions_hash.insert(instruction, 1);
        }
    }

    let mut rearranged = Vec::new();
    for character in ['r', 'v', 'b', 'g', 'y', 'o'] {
        let count = instructions_hash.get(&character).copied().unwrap_or(0);
        for _ in 0..count {
            rearranged.push(character);
        }
    }

    rearranged
}
