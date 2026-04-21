# Rocket App

A small REST API built while learning **Rust**, **Rocket**, and **Diesel**. This repository is practice work from the Udemy course:

[**Web Development with Rust, Rocket, and Diesel**](https://www.udemy.com/course/web-dev-with-rust-rocket-diesel/)

## Running

From the project directory:

```bash
cargo run
```

The server listens on the address and port configured in `Rocket.toml` (by default `127.0.0.1:8000`). Ensure the configured SQLite file path is writable so migrations and the app can create or update the database.
