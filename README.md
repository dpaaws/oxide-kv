```markdown
# Oxide-KV

[![Rust](https://img.shields.io/badge/rust-stable-brightgreen.svg)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

A lightweight, async, in-memory key-value store built with Rust — perfect for learning and showcasing clean systems engineering.

---

## ✨ Features

- **Simple TCP protocol** — human-readable text commands
- **Async I/O** — built on Tokio for high concurrency
- **Thread-safe storage** — powered by DashMap for shard-level locking
- **Clean error handling** — ERR responses, `anyhow`-based error propagation
- **Ready-to-demo** — test it with just `nc` or `telnet`
- **Clippy-clean** — zero warnings, idiomatic Rust

---

## 🧱 How It Works

1. A Tokio TCP listener accepts incoming connections.
2. Each connection is handled in its own async task — multiple clients never block each other.
3. The server reads commands line by line:
   - `SET key value`
   - `GET key`
   - `DEL key`
4. All data is stored in a `DashMap`, a concurrent hashmap that splits data into internal shards, allowing parallel reads/writes to different keys without bottlenecking.
5. Responses are sent back immediately.

---

## 📁 Project Structure

```

oxide-kv/
├── Cargo.toml
└── src/
├── main.rs    # TCP server, command parsing, async tasks
└── db.rs      # Core Database struct (SET, GET, DEL)

```

---

## 🚀 Getting Started

### Prerequisites
- Rust toolchain (install via [rustup](https://rustup.rs))

### Build & Run

```bash
git clone https://github.com/yourusername/oxide-kv.git
cd oxide-kv

# Run the server
cargo run
```

You should see:

```
INFO Oxide-KV listening on 127.0.0.1:8080
```

Usage (with netcat)

Open another terminal and connect:

```bash
nc 127.0.0.1 8080
```

Try these commands:

```
SET name Alice
OK
GET name
Alice
SET city Jakarta
OK
GET city
Jakarta
DEL name
OK
GET name
NIL
DEL unknown
NIL
```

The server supports multiple concurrent clients — open several nc sessions and watch them all work simultaneously.

---

🔧 Design Choices

Why DashMap instead of Mutex or RwLock?

· Mutex serializes all access — even reads block each other, causing unnecessary contention.
· RwLock allows concurrent reads but still locks the entire map on any write.
· DashMap divides the map into shards, each with its own lock. Two writes to keys in different shards can proceed in parallel. This gives much higher throughput for mixed workloads, typical of a key‑value store.

Why async?

The store is I/O‑bound. Tokio lets us handle thousands of clients with a small number of OS threads, keeping memory usage low and performance predictable.

---

🧪 Testing

The code passes clippy and cargo check without warnings:

```bash
cargo clippy -- -D warnings
cargo test
```

Manual integration tests can be done with netcat as shown above. For automated testing, you could extend the project with a simple TCP client in Rust.

---

📝 License

MIT — do whatever you want, just give credit.

---

👋 About

Oxide-KV was built as a portfolio project to demonstrate solid Rust fundamentals: async networking, concurrency, safe shared state, and clean module organization. Feel free to fork, extend, or use it as a reference for your own learning.

```
