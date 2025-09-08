pub mod basic_cli;
pub mod pig_latin;
pub mod vec_to_median;
pub mod utils {
    use std::io;

    pub fn s_input() -> String {
        let mut input = String::new();
        loop {
            input.clear();
            match io::stdin().read_line(&mut input) {
                Ok(_) => break,
                Err(_) => println!("Failed to read input, please try again!"),
            }
        }
        input
    }
}
