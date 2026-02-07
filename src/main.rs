pub mod functions;
pub mod types;

use std::time::Duration;

use functions::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let wallet = "0xe3c97b18216f58af4b9c1347d0ee010c42e6a85d";

    let mut reconnect_delay = 1;
    let max_delay = 60;

    loop {
        match monitor_wallet(wallet).await {
            Ok(_) => {
                println!("Connection closed normally");
                reconnect_delay = 1;
            }
            Err(e) => {
                eprintln!("⚠️ Connection issue: {}", e);
                println!("⏳ Reconnecting in {}s...", reconnect_delay);
                tokio::time::sleep(Duration::from_secs(reconnect_delay)).await;
                reconnect_delay = (reconnect_delay * 2).min(max_delay);
            }
        }
    }
}
