use std::collections::HashMap;
use std::io;

#[path = "../utils/file_reader.rs"]
pub mod utils;

//static TEST_FILE_PATH: &str = "inputs/data-test.txt";
static FILE_PATH: &str = "inputs/data.txt";

fn main() -> io::Result<()> {
    print_test_data()
}

pub fn print_test_data() -> io::Result<()> {
    //let data = utils::read_as_int_list(TEST_FILE_PATH)?;
    let data = utils::read_as_int_list(FILE_PATH)?;
    let mut counts: HashMap<i32, usize> = HashMap::new();

    for number in data {
        *counts.entry(number).or_insert(0) += 1;
    }

    let top_product = top_three_multiplied(&counts);
    println!("Top: {top_product}");

    let bottom_product = bottom_three_multiplied(&counts);
    println!("Bottom: {bottom_product}");
    Ok(())
}

pub fn top_three_multiplied(counts: &HashMap<i32, usize>) -> i128 {
    let mut entries: Vec<_> = counts.iter().collect();

    entries.sort_by(|(key_a, count_a), (key_b, count_b)| {
        count_b.cmp(count_a).then_with(|| key_a.cmp(key_b))
    });

    entries
        .into_iter()
        .take(3)
        .map(|(key, _)| i128::from(*key))
        .product()
}

pub fn bottom_three_multiplied(counts: &HashMap<i32, usize>) -> i128 {
    let mut entries: Vec<_> = counts.iter().collect();

    entries.sort_by(|(key_a, count_a), (key_b, count_b)| {
        count_a.cmp(count_b).then_with(|| key_a.cmp(key_b))
    });

    entries
        .into_iter()
        .take(3)
        .map(|(key, _)| i128::from(*key))
        .product()
}
