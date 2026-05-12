use anyhow::Result;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tracing::{info, warn};

mod db;
use db::Database;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let db = Database::new();
    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    info!("Oxide-KV nyala di 127.0.0.1:8080");

    loop {
        let (socket, addr) = listener.accept().await?;
        let db = &db; // db hidup selama server, semua task pinjem reference
        info!("Koneksi baru dari {}", addr);

        tokio::spawn(async move {
            if let Err(e) = handle_client(socket, db).await {
                warn!("Error handle {}: {}", addr, e);
            }
        });
    }
}

async fn handle_client(
    socket: tokio::net::TcpStream,
    db: &Database,
) -> Result<()> {
    let (reader, mut writer) = socket.into_split();
    let mut reader = BufReader::new(reader);
    let mut line = String::new();

    loop {
        line.clear();
        let n = reader.read_line(&mut line).await?;
        if n == 0 {
            break; // client nutup koneksi
        }

        let response = execute_command(db, line.trim());
        writer.write_all(response.as_bytes()).await?;
        writer.write_all(b"\n").await?;
    }
    Ok(())
}

fn execute_command(db: &Database, input: &str) -> String {
    let mut parts = input.split_whitespace();
    let cmd = match parts.next() {
        Some(c) => c.to_uppercase(),
        None => return "ERR perintah kosong".into(),
    };

    match cmd.as_str() {
        "SET" => {
            let key = match parts.next() {
                Some(k) => k.to_string(),
                None => return "ERR key tidak ada".into(),
            };
            let value = parts.collect::<Vec<&str>>().join(" ");
            if value.is_empty() {
                return "ERR value kosong".into();
            }
            db.set(key, value);
            "OK".into()
        }
        "GET" => {
            let key = match parts.next() {
                Some(k) => k,
                None => return "ERR key tidak ada".into(),
            };
            db.get(key).unwrap_or_else(|| "NIL".to_string())
        }
        "DEL" => {
            let key = match parts.next() {
                Some(k) => k,
                None => return "ERR key tidak ada".into(),
            };
            match db.delete(key) {
                Some(_) => "OK".into(),
                None => "NIL".into(),
            }
        }
        _ => "ERR perintah tidak dikenal".into(),
    }
}
