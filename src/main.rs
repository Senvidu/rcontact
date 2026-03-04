mod contact;
mod storage;

use clap::{Parser, Subcommand};
use contact::Contact;
use storage::{load_contacts, next_id, save_contacts};

#[derive(Parser, Debug)]
#[command(name = "rcontact", about = "Contact Book CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Add {
        #[arg(long)]
        name: String,

        #[arg(long)]
        phone: String,

        #[arg(long)]
        email: Option<String>, // optional
    },
    List,
    Search {
        #[arg(long)]
        name: String,
    },
    Delete {
        #[arg(long)]
        id: u32,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Add { name, phone, email } => {
            let mut contacts = load_contacts();
            let id = next_id(&contacts);

            let contact = Contact {
                id,
                name,
                phone,
                email,
            };

            contacts.push(contact); // push
            save_contacts(&contacts);

            println!("✅ Contact added (ID: {})", id);
        }

        Commands::List => {
            let contacts = load_contacts();

            if contacts.is_empty() {
                // is_empty
                println!("No contacts found.");
                return;
            }

            print_table(&contacts);
        }

        Commands::Search { name } => {
            let contacts = load_contacts();

            // case-insensitive partial match
            let query = name.to_lowercase();
            let matches: Vec<Contact> = contacts
                .into_iter()
                .filter(|c| c.name.to_lowercase().contains(&query))
                .collect();

            if matches.is_empty() {
                println!("No matching contacts found.");
                return;
            }

            print_table(&matches);
        }

        Commands::Delete { id } => {
            let mut contacts = load_contacts();
            let before = contacts.len();

            contacts.retain(|c| c.id != id); // retain

            if contacts.len() == before {
                println!("Invalid ID. No contact deleted.");
                return;
            }

            save_contacts(&contacts);
            println!("✅ Contact deleted successfully.");
        }
    }
}

// simple table output (keep it manual for learning)
fn print_table(contacts: &Vec<Contact>) {
    println!("ID | Name | Phone | Email");
    println!("--------------------------------------------");

    for c in contacts {
        let email = c.email.clone().unwrap_or("".to_string());
        println!("{} | {} | {} | {}", c.id, c.name, c.phone, email);
    }
}
