use std::fs;
use std::path::Path;

use crate::contact::Contact;

const FILE_PATH: &str = "contacts.json";

pub fn load_contacts() -> Vec<Contact> {
    if !Path::new(FILE_PATH).exists() {
        return Vec::new();
    }

    let data = fs::read_to_string(FILE_PATH).unwrap_or_else(|_| "[]".to_string());

    // Parse JSON into Vec<Contact>
    serde_json::from_str(&data).unwrap_or_else(|_| Vec::new())
}

pub fn save_contacts(contacts: &Vec<Contact>) {
    let json = serde_json::to_string_pretty(contacts).expect("Failed to serialize contacts");
    fs::write(FILE_PATH, json).expect("Failed to write contacts.json");
}

pub fn next_id(contacts: &Vec<Contact>) -> u32 {
    // Find max id then add 1 (start from 1)
    contacts.iter().map(|c| c.id).max().unwrap_or(0) + 1
}
