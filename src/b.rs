use std::fs::{File, OpenOptions, remove_file};
use std::io::{self, Write, Read, BufRead, BufReader};
use std::path::Path;

fn main() {
    println!(" Please enter your file name:");
    let mut filename = String::new();
    io::stdin().read_line(&mut filename).expect("Failed to read filename");
    let filename = filename.trim(); // Remove newline

    println!(" Please enter your command (backup, restore, delete):");
    let mut command = String::new();
    io::stdin().read_line(&mut command).expect("Failed to read command");
    let command = command.trim(); // Remove newline

    match command {
        "backup" => {
            if let Err(e) = backup_file(filename) {
                eprintln!(" Backup failed: {}", e);
            } else {
                println!(" Backup created: {}.bak", filename);
                log_action("Performed backup\n");
            }
        },
        "restore" => {
            if let Err(e) = restore_file(filename) {
                eprintln!(" Restore failed: {}", e);
            } else {
                println!(" File restored from {}.bak", filename);
                log_action("Performed restore\n");
            }
        },
        "delete" => {
            println!(" Are you sure you want to delete {}? (yes/no)", filename);
            let mut confirm = String::new();
            io::stdin().read_line(&mut confirm).expect("Failed to read confirm");
            if confirm.trim() == "yes" {
                if remove_file(filename).is_ok() {
                    println!(" File deleted.");
                    log_action("Performed delete\n");
                } else {
                    println!(" Could not delete the file.");
                }
            } else {
                println!(" Deletion cancelled.");
            }
        },
        _ => println!(" Unknown command."),
    }
}

fn backup_file(filename: &str) -> io::Result<()> {
    let backup_name = format!("{}.bak", filename);
    let input = File::open(filename)?;
    let reader = BufReader::new(input);
    let mut output = File::create(&backup_name)?;

    for line in reader.lines() {
        writeln!(output, "{}", line?)?;
    }
    Ok(())
}

fn restore_file(filename: &str) -> io::Result<()> {
    let backup_name = format!("{}.bak", filename);
    let input = File::open(backup_name)?;
    let reader = BufReader::new(input);
    let mut output = File::create(filename)?;

    for line in reader.lines() {
        writeln!(output, "{}", line?)?;
    }
    Ok(())
}

fn log_action(action: &str) {
    if let Ok(mut file) = OpenOptions::new().append(true).create(true).open("logfile.txt") {
        let _ = file.write_all(action.as_bytes());
    }
}

// It appends the action string to the file, creating it if it doesn't exist.
// The log file can be used to track operations performed by the user.
// The log file is created in the same directory as the executable.
// Each action is logged with a newline for clarity.
// The log file can be useful for debugging or auditing purposes.