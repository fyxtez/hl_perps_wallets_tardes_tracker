use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use tokio::time::{Duration, timeout};
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message};

use crate::types::*;

pub fn print_trade(fill: &Fill) {
    let is_long = fill.side == "B";
    let emoji = if is_long { "🟢" } else { "🔴" };
    let direction = if is_long { "LONG" } else { "SHORT" };

    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("{} NEW TRADE DETECTED!", emoji);
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Symbol:    {}", fill.coin);
    println!("Direction: {} {}", emoji, direction);
    println!("Action:    {}", fill.dir);
    println!("Price:     ${}", fill.px);
    println!("Size:      {}", fill.sz);
    println!("Time:      {}", fill.time);
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
}

pub async fn monitor_wallet(wallet: &str) -> Result<(), Box<dyn std::error::Error>> {
    let url = "wss://api.hyperliquid.xyz/ws";

    println!("Connecting to Hyperliquid WebSocket...");

    let ws_stream = match timeout(Duration::from_secs(10), connect_async(url)).await {
        Ok(Ok((stream, _))) => stream,
        Ok(Err(e)) => return Err(format!("WebSocket error: {}", e).into()),
        Err(_) => return Err("Connection timeout".into()),
    };

    let (mut write, mut read) = ws_stream.split();

    let subscribe_msg = SubscriptionRequest {
        method: "subscribe".to_string(),
        subscription: Subscription {
            sub_type: "userEvents".to_string(),
            user: wallet.to_string(),
        },
    };

    write
        .send(Message::Text(serde_json::to_string(&subscribe_msg)?))
        .await?;

    println!("✅ Subscribed to wallet: {}", wallet);
    println!("Waiting for trades...\n");

    // Hyperliquid application-level heartbeat
    let mut heartbeat = tokio::time::interval(Duration::from_secs(25));

    loop {
        tokio::select! {
            msg = read.next() => {
                match msg {
                    Some(Ok(Message::Text(text))) => {
                        // Ignore heartbeat acknowledgements
                        if text == "{\"channel\":\"pong\"}" {
                            continue;
                        }

                        if let Ok(response) = serde_json::from_str::<WebSocketResponse>(&text) {
                            match response.channel.as_str() {
                                "subscriptionResponse" => {
                                    println!("✅ Subscription confirmed!");
                                }
                                "user" => {
                                    if let Some(fills) = response.data.get("fills") {
                                        if let Ok(fills_vec) =
                                            serde_json::from_value::<Vec<Fill>>(fills.clone())
                                        {
                                            for fill in fills_vec {
                                                print_trade(&fill);
                                            }
                                        }
                                    }
                                }
                                "error" => {
                                    println!("❌ Error: {:?}", response.data);
                                }
                                _ => {}
                            }
                        }
                    }

                    Some(Ok(Message::Close(frame))) => {
                        println!("⚠️ Connection closed: {:?}", frame);
                        break;
                    }

                    Some(Err(e)) => {
                        println!("⚠️ WebSocket error: {}", e);
                        break;
                    }

                    None => {
                        println!("⚠️ Stream ended");
                        break;
                    }

                    _ => {}
                }
            }

            // Send Hyperliquid heartbeat
            _ = heartbeat.tick() => {
                let ping = json!({ "method": "ping" }).to_string();

                if let Err(e) = write.send(Message::Text(ping)).await {
                    println!("⚠️ Failed to send heartbeat: {}", e);
                    break;
                }
            }
        }
    }

    Ok(())
}
