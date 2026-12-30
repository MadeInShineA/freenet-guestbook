use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "ts-rs", derive(ts_rs::TS), ts(export))]
pub struct Sender {
    pub username: String,
}

#[derive(Serialize, Deserialize, PartialEq, Eq)]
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

impl GuestBook {
    pub fn merge(&mut self, other: GuestBook) {
        for message in other.messages {
            if !self.messages.contains(&message) {
                self.messages.push(message);
            }
        }

        self.messages.sort_by(|a, b| {
            a.created_at
                .cmp(&b.created_at)
                .then_with(|| a.sender.username.cmp(&b.sender.username))
                .then_with(|| a.content.cmp(&b.content))
        });
    }
}
