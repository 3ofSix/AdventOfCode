use std::io::{self, Write};

use aoc2026::input::{self, Kind};
use aoc2026::{Day, days};

/// Print `prompt`, read one trimmed line. Returns `None` on EOF.
fn ask(prompt: &str) -> Option<String> {
    print!("{prompt}");
    io::stdout().flush().ok()?;
    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line.trim().to_string()),
    }
}

fn pick_day(days: &[Box<dyn Day>]) -> Option<&dyn Day> {
    let available: Vec<String> = days.iter().map(|d| d.number().to_string()).collect();
    loop {
        let answer = ask(&format!("Day [{}] (q to quit): ", available.join(", ")))?;
        if answer.eq_ignore_ascii_case("q") {
            return None;
        }
        match answer.parse::<u8>() {
            Ok(n) => {
                if let Some(day) = days.iter().find(|d| d.number() == n) {
                    return Some(day.as_ref());
                }
                println!("Day {n} is not implemented yet.");
            }
            Err(_) => println!("Please enter a day number."),
        }
    }
}

fn pick_part() -> Option<u8> {
    loop {
        match ask("Part (1/2): ")?.as_str() {
            "1" => return Some(1),
            "2" => return Some(2),
            _ => println!("Please enter 1 or 2."),
        }
    }
}

fn pick_kind(part: u8) -> Option<Kind> {
    loop {
        match ask("Input: (e)xample or (r)eal? ")?.to_lowercase().as_str() {
            "e" | "example" => return Some(Kind::Example(part)),
            "r" | "real" => return Some(Kind::Real),
            _ => println!("Please enter e or r."),
        }
    }
}

fn main() {
    // clear the screen (works on Windows, Linux, and macOS)
    print!("\x1B[2J\x1B[1;1H");
    let days = days::all();
    println!("Advent of Code 2026");

    while let Some(day) = pick_day(&days) {
        let Some(part) = pick_part() else { break };
        let Some(kind) = pick_kind(part) else { break };

        match input::read(day.number(), kind) {
            Ok(text) => {
                let answer = match part {
                    1 => day.part1(&text),
                    _ => day.part2(&text),
                };
                println!("\nDay {} part {part} ({kind:?}): {answer}\n", day.number());
            }
            Err(e) => println!("\n{e}\n"),
        }
    }
}
