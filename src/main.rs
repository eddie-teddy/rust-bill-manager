use std::collections::HashMap;
use std::io::{self, Write};

// ─── Data ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
struct Bill {
    name: String,
    amount: f64,
}

struct Bills {
    inner: HashMap<String, Bill>,
}

impl Bills {
    fn new() -> Self {
        Bills {
            inner: HashMap::new(),
        }
    }

    fn add(&mut self, bill: Bill) {
        self.inner.insert(bill.name.clone(), bill);
    }

    fn remove(&mut self, name: &str) -> bool {
        self.inner.remove(name).is_some()
    }

    fn update(&mut self, name: &str, new_amount: f64) -> bool {
        if let Some(bill) = self.inner.get_mut(name) {
            bill.amount = new_amount;
            true
        } else {
            false
        }
    }

    fn get_all(&self) -> Vec<&Bill> {
        let mut bills: Vec<&Bill> = self.inner.values().collect();
        bills.sort_by(|a, b| a.name.cmp(&b.name));
        bills
    }
}

// ─── Input helpers ────────────────────────────────────────────────────────────

fn get_input(prompt: &str) -> Option<String> {
    print!("{}", prompt);
    io::stdout().flush().ok()?;

    let mut buf = String::new();
    io::stdin().read_line(&mut buf).ok()?;

    let trimmed = buf.trim().to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

fn get_amount(prompt: &str) -> Option<f64> {
    let input = get_input(prompt)?;
    input.parse::<f64>().ok().filter(|&n| n >= 0.0)
}

// ─── Menu actions ─────────────────────────────────────────────────────────────

fn add_bill(bills: &mut Bills) {
    println!("\n── Add Bill ─────────────────");
    let name = match get_input("  Bill name: ") {
        Some(n) => n,
        None => {
            println!("  ✗ Name cannot be empty.");
            return;
        }
    };
    let amount = match get_amount("  Amount owed ($): ") {
        Some(a) => a,
        None => {
            println!("  ✗ Invalid amount.");
            return;
        }
    };

    bills.add(Bill { name: name.clone(), amount });
    println!("  ✓ '{}' (${:.2}) added.", name, amount);
}

fn view_bills(bills: &Bills) {
    println!("\n── All Bills ────────────────");
    let all = bills.get_all();
    if all.is_empty() {
        println!("  (no bills on record)");
        return;
    }
    println!("  {:<25} {}", "Name", "Amount");
    println!("  {}", "─".repeat(35));
    for bill in &all {
        println!("  {:<25} ${:.2}", bill.name, bill.amount);
    }
    println!("  {}", "─".repeat(35));
    let total: f64 = all.iter().map(|b| b.amount).sum();
    println!("  {:<25} ${:.2}", "TOTAL", total);
}

fn remove_bill(bills: &mut Bills) {
    println!("\n── Remove Bill ──────────────");
    view_bills(bills);
    let name = match get_input("\n  Bill name to remove (or leave blank to cancel): ") {
        Some(n) => n,
        None => {
            println!("  ↩ Cancelled.");
            return;
        }
    };
    if bills.remove(&name) {
        println!("  ✓ '{}' removed.", name);
    } else {
        println!("  ✗ '{}' not found.", name);
    }
}

fn edit_bill(bills: &mut Bills) {
    println!("\n── Edit Bill ────────────────");
    view_bills(bills);

    let name = match get_input("\n  Bill name to edit (or leave blank to cancel): ") {
        Some(n) => n,
        None => {
            println!("  ↩ Cancelled.");
            return;
        }
    };

    if !bills.inner.contains_key(&name) {
        println!("  ✗ '{}' not found.", name);
        return;
    }

    let new_amount = match get_amount(&format!("  New amount for '{}' ($): ", name)) {
        Some(a) => a,
        None => {
            println!("  ✗ Invalid amount. No changes made.");
            return;
        }
    };

    if bills.update(&name, new_amount) {
        println!("  ✓ '{}' updated to ${:.2}.", name, new_amount);
    }
}

// ─── Main menu ────────────────────────────────────────────────────────────────

fn print_menu() {
    println!();
    println!("╔══════════════════════════════╗");
    println!("║      BILL MANAGER  v1.0      ║");
    println!("╠══════════════════════════════╣");
    println!("║  1. Add bill                 ║");
    println!("║  2. View bills               ║");
    println!("║  3. Remove bill              ║");
    println!("║  4. Edit bill                ║");
    println!("║  q. Quit                     ║");
    println!("╚══════════════════════════════╝");
    print!("  Choice: ");
    io::stdout().flush().unwrap();
}

fn main() {
    let mut bills = Bills::new();

    loop {
        print_menu();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let choice = input.trim();

        match choice {
            "1" => add_bill(&mut bills),
            "2" => view_bills(&bills),
            "3" => remove_bill(&mut bills),
            "4" => edit_bill(&mut bills),
            "q" | "Q" | "quit" | "exit" => {
                println!("\n  Goodbye! 👋\n");
                break;
            }
            _ => println!("\n  ✗ Unknown option '{}'.", choice),
        }
    }
}
