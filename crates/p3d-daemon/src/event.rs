//! What the service tells whichever front end is attached.
use serde_json::{json, Value};

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// Something in the snapshot changed.
    Changed,
    /// On-screen banner for a headset button.
    Banner { title: String, detail: String },
    /// System notification.
    Notify { body: String },
    /// Bring the window to the front.
    Show,
}

impl Event {
    pub fn to_json(&self) -> Value {
        match self {
            Self::Changed => json!({"event": "changed"}),
            Self::Banner { title, detail } => json!({"event": "banner", "title": title, "detail": detail}),
            Self::Notify { body } => json!({"event": "notify", "body": body}),
            Self::Show => json!({"event": "show"}),
        }
    }
}
