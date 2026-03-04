# rcontact — Contact Book CLI (Rust)

A simple **Rust Command Line Application** to manage contacts using:

- `clap` for argument parsing  
- `serde` + `serde_json` for JSON storage  
- Local persistent file: `contacts.json`

---

# Features

- Add a contact (name + phone required, email optional)
- List all contacts (table output)
- Search contacts by partial name (case-insensitive)
- Delete contact by ID
- Auto-incrementing IDs

---

# Requirements

Rust with Cargo installed.

Check installation:

```bash
rustc --version
cargo --version
```

---

# How to Run (Development)

From the project folder:

```bash
cargo build
cargo run -- --help
```

---

# Commands (Development Mode)

> **Important:** When using `cargo run`, you must include `--` before your application arguments.

## Add Contact

```bash
cargo run -- add --name "John Doe" --phone "0771234567" --email "john@gmail.com"
```

## List Contacts

```bash
cargo run -- list
```

## Search Contacts

```bash
cargo run -- search --name "john"
```

## Delete Contact

```bash
cargo run -- delete --id 1
```

---

# Run as `rcontact` (Without `cargo run`)

## Option A — Run Compiled Binary Directly

Build release version:

```bash
cargo build --release
```

Run the binary:

```bash
./target/release/rcontact --help
```

Example:

```bash
./target/release/rcontact add --name "John Doe" --phone "0771234567" --email "john@gmail.com"

./target/release/rcontact list
```

---

## Option B — Install Locally (Recommended)

Install the CLI tool locally:

```bash
cargo install --path .
```

Now you can run it globally:

```bash
rcontact add --name "John Doe" --phone "0771234567" --email "john@gmail.com"

rcontact list

rcontact search --name "John"

rcontact delete --id 1
```

---

# Data Storage

Contacts are stored in a local file:

```
contacts.json
```

This file is **created and updated automatically** when contacts are added or deleted.

---

# Project Structure

```
rcontact/
│
├── src/
│   ├── main.rs
│   ├── contact.rs
│   └── storage.rs
│
├── Cargo.toml
├── README.md
└── .gitignore
```

---

# Example Workflow

Add contacts:

```bash
rcontact add --name "Alice" --phone "0712345678"
rcontact add --name "Bob" --phone "0771111111" --email "bob@gmail.com"
```

List contacts:

```bash
rcontact list
```

Search contacts:

```bash
rcontact search --name "ali"
```

Delete contact:

```bash
rcontact delete --id 1
```

---

# License

This project is open-source and free to use.