use std::io::{self, BufRead};
use chrono::Local;
use std::fs::{File, OpenOptions};
use std::io::Write;


/// Reads a line of text from the console after displaying a prompt.
/// 
/// Arguments:
/// A `message` - A string displayed to the user as a prompt.
///
/// Returns:
/// A `String` containing the trimmed user input.
fn get_input(message: String) -> String {

    // Create a mutable string to store user input
    let mut input = String::new();
    
    // Display the prompt message
    println!("{message}");

    // Read the full line
    io::stdin().read_line(&mut input).expect("Error reading line");
    // println!("{input}");

    // Remove trailing newline and whitespace
    let input = input.trim();

    // Return the cleaned string
    return input.to_string();
}

/// Adds a new journal entry to the "journal.txt" file.
///
/// This function:
/// - Gets the current date and time.
/// - Prompts the user for their mood and thoughts.
/// - Formats the entry and appends it to the journal file.
/// - Confirms that the entry was saved successfully.
fn add_new_entry() {

    // Color codes for terminal output
    let green = "\x1b[32m";
    let reset = "\x1b[0m";

    // Get current local date and time
    let date_now = Local::now();
    let date_formatted = date_now.format("%Y-%b-%d %H:%M").to_string();

    println!("");

    // Ask for user's mood
    let mood = get_input("In three words, tell me your mood".to_string());

    println!("");

    // Ask for user's thoughts
    let thoughts = get_input("What are your thoughts now?".to_string());

    // Create a formatted journal entry
    let diary_entry = format!("[{date_formatted}] {mood} - {thoughts}");
    // println!("{}", diary_entry);

    // Open the file (append a new line if the file exists, create the file if not)
    let mut file = OpenOptions::new().append(true).create(true).open("journal.txt").expect("Cannot open File");

    // Write the new entry to the file with a newline
    writeln!(file, "{diary_entry}").expect("Cannot open File");

    // Print sucess message in green :)
    println!("\n{green}New entry saved sucessfully!{reset}\n");
    
}

/// Reads the last 10 journal entries from the "journal.txt" file
/// and prints them to the console.
///
/// Uses:
/// - `BufReader` to read the file line by line.
/// - `Vec<String>` to store all lines.
/// - Slicing to display only the last N (up to 10) entries.
fn get_last_entries() {

    // Underline formatting for title
    let start_sub = "\x1B[4m";
    let end_sub = "\x1B[24m";

     // Attempt to open the journal file
    let file = File::open("journal.txt"). expect("Archive not available");

    let reader = io::BufReader::new(file);

    // Collect all lines into a Vec
    let entries: Vec<String> = reader.lines().filter_map(Result::ok).collect();
    
    let n = 10; // Show last 10 entries
    let total = entries.len();
    let start = if total > n { total - n } else { 0 };

    println!("\n{start_sub}Last entries:\n{end_sub}");

    let mut i = 0; // Index for formatting

    // Iterate through the last entries and display them
    for entry in &entries[start..] {

        i += 1;
        println!("{i}. {entry}");
    }

    println!("");
}

/// Main entry point of the Journal Program.
///
/// Displays the main menu and handles user choices.
/// 
/// Options:
/// 1. Add a new entry
/// 2. View the last 10 entries
/// 3. Exit the program
fn main() {

    println!("Welcome to your Mood Journal!");

    // Variable to store the user's menu choice
    let mut menu_choice = "0".to_string();

    // Continue looping until the user chooses to exit (option 3)
    while menu_choice != "3" {

        menu_choice.clear();

        // Display menu options
        println!("Menu Options:");
        println!("1. Write a New Entry");
        println!("2. Read Last 10 Entries");
        println!("3. Exit\n");
        
        // Get user choice
        menu_choice = get_input("What would you like to do? ".to_string());

        // Match user's choice to the correct function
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
    
        // Wait for user validation before showing menu again
        println!("\nPress ENTER to go back to Main Menu...\n");
        io::stdin().read_line(&mut menu_choice).expect("Error reading line");

    }

}
