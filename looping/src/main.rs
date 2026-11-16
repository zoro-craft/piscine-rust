use std::io;
fn main() {
    let raddle = "The letter e";
    let mut trials = 0;
    loop {
        trials += 1;
        println!("I am the beginning of the end, and the end of time and space. I am essential to creation, and I surround every place. What am I?");
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed");
        if input.trim() == raddle {
            println!("Number of trials: {}", trials);
            break;
        }
    }
}
