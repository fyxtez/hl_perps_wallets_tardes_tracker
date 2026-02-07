use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SubscriptionRequest {
    pub method: String,
    pub subscription: Subscription,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Subscription {
    #[serde(rename = "type")]
    pub sub_type: String,
    pub user: String,
}

#[derive(Debug, Deserialize)]
pub struct WebSocketResponse {
    pub channel: String,
    pub data: serde_json::Value,
}

#[derive(Debug, Deserialize)]
pub struct Fill {
    pub coin: String,
    pub side: String,
    pub px: String,
    pub sz: String,
    pub time: u64,
    pub dir: String,
}
