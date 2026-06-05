use std::io::{self, Write};

pub fn show_limit_menu_choice(true_n: usize, limit_n: usize, false_n: usize) -> i32 {
    println!("\n╔═══════════════════════════════════════════════════════════════════╗");
    println!("║           LIMIT CHROMOSOME MANAGEMENT MENU                       ║");
    println!("╚═══════════════════════════════════════════════════════════════════╝\n");
    println!("Current Population Status:");
    println!("  ✓ TRUE Pool:  {} chromosomes", true_n);
    println!("  ⧗ LIMIT Pool: {} chromosomes (uncertain solutions)", limit_n);
    println!("  ✗ FALSE Pool: {} chromosomes\n", false_n);
    println!("═══════════════════════════════════════════════════════════════════");
    println!("What would you like to do with LIMIT chromosomes?");
    println!("═══════════════════════════════════════════════════════════════════");
    println!("  1. Convert ALL LIMIT → TRUE (phase-2 on promoted cohort only)");
    println!("  2. Convert ALL LIMIT → FALSE (discard — phase-1 best unchanged)");
    println!("  3. Convert X% LIMIT → TRUE, remaining discarded");
    println!("  4. Exit without LIMIT post-processing");
    println!("═══════════════════════════════════════════════════════════════════\n");

    loop {
        print!("Enter your choice (1-4): ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        match input.trim().parse::<i32>() {
            Ok(choice) if (1..=4).contains(&choice) => return choice,
            _ => println!("❌ Invalid input! Please enter 1, 2, 3, or 4."),
        }
    }
}

pub fn get_limit_percentage_input() -> f32 {
    loop {
        print!("Enter percentage to convert to TRUE (0-100): ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        match input.trim().parse::<f32>() {
            Ok(pct) if (0.0..=100.0).contains(&pct) => return pct,
            _ => println!("❌ Invalid input! Please enter a number between 0 and 100."),
        }
    }
}
