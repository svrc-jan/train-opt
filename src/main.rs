use train_opt::instance::load::load_instance;

use std::{env, process};

fn main() {
    let mut args = env::args();
    let _prog = args.next();
    let path = match args.next() {
        Some(p) => p,
        None => {
            eprintln!("Usage: train-opt <path>");
            process::exit(1);
        }
    };

    let instance = match load_instance(&path) {
        Ok(inst) => inst,
        Err(e) => {
            eprintln!("Failed to load instance: {}", e);
            process::exit(1);
        }
    };

    for (i, train) in instance.trains.iter().enumerate() {
        println!("Train {}: {:?}", i, train.len());
    }
}
