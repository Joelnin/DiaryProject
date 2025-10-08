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


fn add_new_entry() {

    let green = "\x1b[32m";
    let reset = "\x1b[0m";
    let date_now = Local::now();
    let date_formatted = date_now.format("%Y-%b-%d %H:%M").to_string();

    println!("");
    let mood = get_input("In three words, tell me your mood".to_string());

    println!("");
    let thoughts = get_input("What are your thoughts now?".to_string());

    let diary_entry = format!("[{date_formatted}] {mood} - {thoughts}");
    // println!("{}", diary_entry);

    let mut file = OpenOptions::new().append(true).create(true).open("journal.txt").expect("Cannot open File");

    writeln!(file, "{diary_entry}").expect("Cannot open File");

    println!("\n{green}New entry saved sucessfully!{reset}\n");
    
}

fn get_last_entries() {

    let start_sub = "\x1B[4m";
    let end_sub = "\x1B[24m";
    let file = File::open("journal.txt"). expect("Archive not available");

    let reader = io::BufReader::new(file);

    let entries: Vec<String> = reader.lines().filter_map(Result::ok).collect();
    
    let n = 10; // Show last 10 entries
    let total = entries.len();
    let start = if total > n { total - n } else { 0 };

    println!("\n{start_sub}Last entries:\n{end_sub}");

    let mut i = 0;

    for entry in &entries[start..] {

        i += 1;
        println!("{i}. {entry}");
    }

    println!("");
}


fn main() {

    println!("Welcome to your Mood Journal!");

    let mut menu_choice = "0".to_string();

    while menu_choice != "3" {

        menu_choice.clear();

        println!("Menu Options:");
        println!("1. Write a New Entry");
        println!("2. Read Last 10 Entries");
        println!("3. Exit\n");
        
        menu_choice = get_input("What would you like to do? ".to_string());

        if menu_choice == "1" { // Add Entry Option

            add_new_entry();
            
        } else if menu_choice == "2" { // Read Last 10 Entries Option

            get_last_entries();

        } else if menu_choice == "3" { // Exit

            println!("Bye! See you soon.");
            break;

        } else {

            println!("Invalid request.");
        }
    
        println!("\nPress ENTER to go back to Main Menu...\n");
        io::stdin().read_line(&mut menu_choice).expect("Error reading line");

    }

}
