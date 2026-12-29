use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[cfg_attr(feature = "ts-rs", derive(ts_rs::TS), ts(export))]
pub struct Sender {
    pub username: String,
}

#[derive(Serialize, Deserialize)]
#[cfg_attr(feature = "ts-rs", derive(ts_rs::TS), ts(export))]
pub struct Message {
    pub sender: Sender,
    pub content: String,
    #[cfg_attr(feature = "ts-rs", ts(type = "number"))]
    pub created_at: u64,
}

#[derive(Serialize, Deserialize)]
#[cfg_attr(feature = "ts-rs", derive(ts_rs::TS), ts(export))]
pub struct GuestBook {
    pub messages: Vec<Message>,
}
