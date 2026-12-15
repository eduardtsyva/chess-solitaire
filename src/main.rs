fn main() {
    println!("Chess time!");
    print_board();
}

fn print_board() {
    let labels: [&str; 9] = [" ","a", "b", "c", "d", "e", "f", "g", "h"];
    for el in labels{
        print!("{el}");
    }
    println!();
    for i in (1..9).rev() {
        print!("{i}");
        for _j in 0..8 {
            print!(".");
        }
        print!("{i}");
        println!();
    }
    for el in labels{
        print!("{el}");
    }
    println!();
}