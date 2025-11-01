use std::env;

fn main() {
    let args = env::args().collect::<Vec<String>>();
    if args.len() < 2 {
        println!("Usage: mario [position] [height]");
        return;
    }
    match args[1].as_str() {
        "right" => print_right(args[2].parse().unwrap()),
        "left" => print_left(args[2].parse().unwrap()),
        "center" => print_center(args[2].parse().unwrap()),
        _ => println!("Invalid position, {}", args[1]),
    }
}

fn print_right(h: i32) {
    let mut j = 1;
    for _ in 1..=h {
        for _ in 1..=j {
            print!("#");
        }
        println!();
        j += 1;
    }
}

fn print_left(h: i32) {
    for i in 1..=h {
        for _ in 0..(h - i) {
            print!(" ");
        }
        for _ in 1..=i {
            print!("#");
        }
        println!();
    }
}

fn print_center(h: i32) {
    let mut hash_no = 0;
    for i in 1..=h {
        if i == 1 {
            hash_no += 1;
        } else {
            hash_no += 2;
        }
    }
    let equ_space = (hash_no as f32 / 2.0).floor();
    let mut odds = vec![1];
    odds.extend((3..=hash_no).step_by(2));
    for i in 0..h {
        for _ in 0..(equ_space as i32 - i) {
            print!(" ");
        }
        let curr = odds[i as usize];
        for _ in 0..curr {
            print!("#");
        }
        for _ in 0..(equ_space as i32 - i) {
            print!(" ");
        }
        println!();
    }
}
