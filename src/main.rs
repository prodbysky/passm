use std::{path::Path, process::exit};

use colorized::{Color, Colors};



fn main() {
    let mut args = std::env::args();
    let mut db_file_path = dirs::home_dir().unwrap();
    db_file_path.push(".passm");

    let program_name = args.next().unwrap();
    if args.len() < 1 {
        println!("[{}]: Missing arguments", "ERR".color(Colors::RedFg));
        usage(&program_name);
        return;
    }

    let args_vec: Vec<_> = args.collect();
    let args: &[String] = args_vec.as_ref();
    while !args.is_empty() {
        let sub_command = args[0].clone();
        match sub_command.as_str() {
            "list" | "l" => {
                list(&db_file_path);
                return;
            }
            "clear" | "c" => {
                clear(&db_file_path);
                return;
            }
            "init" | "i" => {
                init(&db_file_path);
                return;
            }
            "add" | "a" => {
                add(&db_file_path, &program_name, args);
                return;
            }
            "remove" | "r" => {
                remove(&db_file_path, &program_name, args);
                return;
            }
            unknown => {
                println!("[{}]: Unknown subcommand {unknown}", "ERR".color(Colors::RedFg));
                usage(&program_name);
                break;
            }
        }
    }
}

fn usage(program_name: &str) {
    println!("Usage:");
    println!("  {program_name} ([Subcommand] [Arguments])");
    println!("  Subcommands:");
    println!("    init [i]: Initialize passm");
    println!("    add [a] <Location> <User> <Pass> : Add a username and password pair");
    println!("    remove [r]                <Index> : Remove a username and password pair");
    println!("    list [l]                         : List all stored password and username pairs");
    println!("    clear [c]                        : Clear all stored password and username pairs");
}

fn get_db(p: &Path) -> Database {
    if !p.exists() {
        println!("[{}]: passm has not been initilized (help: do init)", "ERR".color(Colors::RedFg));
        exit(0);
    }
    let file = std::fs::read(p).unwrap();
    serde_json::from_slice(&file).unwrap()
}

fn put_db(db: &Database, p: &Path) {
    std::fs::write(p, serde_json::to_string(db).unwrap()).unwrap();
}

fn list(p: &Path) {
    let db = get_db(p);
    for Entry { location, name, pass } in &db.pairs {
        println!("@{location}: {name} - {pass}");
    }
}

fn clear(p: &Path) {
    let mut db = get_db(&p);
    db.pairs.clear();
    std::fs::write(&p, serde_json::to_string(&db).unwrap()).unwrap();
}

fn init(p: &Path) {
    if p.exists() { 
        println!("[{}]: passm already initialized doing nothing", "WARN".color(Colors::YellowFg));
        println!("[{}]: If you want to reset and recreate the file do `reset` and then do `init` ", "INFO".color(Colors::BlueFg));
        return;
    }
    println!("[{}]: Initlializing.", "INFO".color(Colors::BlueFg));
    put_db(&Database {pairs: vec![]}, p);
    println!("[{}]: passm initialized feel free to use it :)", "INFO".color(Colors::BlueFg));
}

fn add(p: &Path, program_name: &str, mut args: &[String]) {
    let mut db = get_db(p);
    args = &args[1..];
    if args.len() < 3 {
        println!("[{}]: Not enough arguments provided for `add` subcommand", "ERR".color(Colors::RedFg));
        usage(&program_name);
        return;
    }
    let location = args[0].clone();
    let name = args[1].clone();
    let pass = args[2].clone();
    println!("[{}]: Added login details: @{location}, {name} : {pass}", "INFO".color(Colors::BlueFg));
    db.pairs.push(Entry { location, name, pass });
    put_db(&db, &p);
}

fn remove(p: &Path, program_name: &str, mut args: &[String]) {
    let mut db = get_db(p);
    args = &args[1..];
    if args.len() < 1 {
        println!("[{}]: Not enough arguments provided for `remove` subcommand", "ERR".color(Colors::RedFg));
        usage(&program_name);
        return;
    }
    let index = args[0].clone().parse::<usize>().unwrap();
    if index > db.pairs.len()  {
        println!("[{}]: Login index out of range", "ERR".color(Colors::RedFg));
        return;
    }
    println!("[{}]: Removed login details: @{}: {} - {}", "INFO".color(Colors::BlueFg), &db.pairs[index].location, &db.pairs[index].name, &db.pairs[index].pass);
    db.pairs.remove(index);
    put_db(&db, p);
    return;
}

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
struct Entry {
    location: String,
    name: String,
    pass: String,
}
#[derive(Debug, Deserialize, Serialize)]
struct Database {
    pairs: Vec<Entry>
}
