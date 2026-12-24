//! The permission broker: the one gate that risky actions must pass.
//!
//! This is ordinary code, not an instruction to the AI, so it can't be talked
//! round. The AI has no way to call `approve`; only a click in Jack's window does.

use std::collections::HashMap;
use std::sync::Mutex;

/// Every action that needs a yes, every single time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    DeleteConversation { id: i64, title: String },
    ClearActivityLog,
    Forget { id: i64, what: String },
    ForgetEverything,
    DeleteCourse { id: String, name: String },
}

impl Action {
    /// Plain words describing the real action, written by code and not by the AI.
    pub fn describe(&self) -> String {
        match self {
            Action::DeleteConversation { title, .. } => {
                format!("Permanently delete the conversation “{title}”")
            }
            Action::ClearActivityLog => "Permanently clear the activity log".into(),
            Action::Forget { what, .. } => format!("Forget “{what}”"),
            Action::ForgetEverything => "Forget everything you asked me to remember".into(),
            Action::DeleteCourse { name, .. } => {
                format!("Permanently delete your course “{name}” and its progress")
            }
        }
    }
}

#[derive(Default)]
pub struct Broker {
    waiting: Mutex<(u64, HashMap<u64, Action>)>,
}

impl Broker {
    /// Holds the action until the person answers. The number identifies this one request.
    pub fn request(&self, action: Action) -> u64 {
        let mut waiting = self.waiting.lock().unwrap();
        waiting.0 += 1;
        let id = waiting.0;
        waiting.1.insert(id, action);
        id
    }

    /// Takes the action out, whether it was allowed or refused. Works only once.
    pub fn take(&self, id: u64) -> Option<Action> {
        self.waiting.lock().unwrap().1.remove(&id)
    }

    /// Emergency stop: forget everything that was waiting.
    pub fn cancel_all(&self) {
        self.waiting.lock().unwrap().1.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_approval_works_only_once() {
        let broker = Broker::default();
        let id = broker.request(Action::ClearActivityLog);
        assert_eq!(broker.take(id), Some(Action::ClearActivityLog));
        assert_eq!(broker.take(id), None);
        assert_ne!(broker.request(Action::ClearActivityLog), id);
    }

    #[test]
    fn a_cancelled_request_cannot_be_approved() {
        let broker = Broker::default();
        let id = broker.request(Action::ClearActivityLog);
        broker.cancel_all();
        assert_eq!(broker.take(id), None);
    }
}
