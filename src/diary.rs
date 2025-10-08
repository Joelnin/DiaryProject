use std::arch::x86_64::_MM_PERM_ENUM;
use std::io::{self, BufRead};
use chrono::Local;
use std::fs::{File, OpenOptions};
use std::io::Write;

fn get_input(message: String) -> String {

    let mut input = String::new();
    
    println!("{message}");
    io::stdin().read_line(&mut input).expect("Error reading line");
    // println!("{input}");

    let input = input.trim();

    return input.to_string();
}

fn get_last_entries() {

    let file = File::open("journal.txt"). expect("Archive not available");

    let reader = io::BufReader::new(file);

    let entries: Vec<String> = reader.lines().filter_map(Result::ok).collect();
    
    let n = 10; // Show last 10 entries
    let total = entries.len();
    let start = if total > n { total - n } else { 0 };

    println!("Last entries:");

    let mut i = 0;

    for entry in &entries[start..] {

        i += 1;
        println!("{i}. {entry}");
    }
}

fn get_new_entry() {

    let date_now = Local::now();
    let date_formatted = date_now.format("%Y-%b-%d %H:%M").to_string();

    // let mut mood = String::new();
    // println!("In three words, tell me your mood");
    // io::stdin().read_line(&mut mood).expect("Error reading line");
    // // println!("Your mood is: {mood}");
    // let mood = mood.trim();

    let mood = get_input("In three words, tell me your mood".to_string());


    // let mut thoughts  = String::new();
    // println!("What are your thoughts now?");
    // io::stdin().read_line(&mut thoughts).expect("Error reading line");
    // // println!("Your feelings are: {}", thoughts);
    // let thoughts = thoughts.trim();

    let thoughts = get_input("What are your thoughts now?".to_string());

    let diary_entry = format!("[{date_formatted}] {mood} - {thoughts}");
    // println!("{}", diary_entry);

    let mut file = OpenOptions::new().append(true).create(true).open("journal.txt").expect("Cannot open File");

    writeln!(file, "{diary_entry}").expect("Cannot open File");

    println!("New entry saved sucessfully!")
    
}


fn main() {

    println!("Welcome to your Mood Journal!");

    let mut menu_choice = "0".to_string();

    while menu_choice != "3" {

        println!("Menu Options:");
        println!("1. Write a New Entry");
        println!("2. Read Last 10 Entries");
        println!("3. Exit\n");
        
        menu_choice.clear();
        menu_choice = get_input("What would you like to do? ".to_string());

        while menu_choice != "3" || menu_choice != "2" || menu_choice != "1" {
            menu_choice.clear();
            println!("Invalid request");
            menu_choice = get_input("Please choose between 1-3: ".to_string());
        }

        match menu_choice! {
            _ 
        };

        match &menu_choice{

            "1" => {

            },
            "2" => {

            },
            _ => {

            },
        
        };





    }


    



}
