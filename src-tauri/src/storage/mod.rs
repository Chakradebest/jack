//! Jack's database: one file on this PC, holding chats, settings and the log.

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use rusqlite::{params, Connection, OptionalExtension, Result};
use serde::Serialize;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS conversations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);
CREATE TABLE IF NOT EXISTS messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    conversation_id INTEGER NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    role TEXT NOT NULL CHECK (role IN ('user','assistant')),
    content TEXT NOT NULL,
    looked_at TEXT
);
CREATE INDEX IF NOT EXISTS messages_by_conversation ON messages(conversation_id, id);
CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS activity (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    what TEXT NOT NULL,
    approved_by TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS memories (id INTEGER PRIMARY KEY AUTOINCREMENT, what TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS courses (id INTEGER PRIMARY KEY AUTOINCREMENT, course TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS learned (course TEXT NOT NULL, lesson TEXT NOT NULL, PRIMARY KEY (course, lesson));";

#[derive(Debug, Clone, Serialize)]
pub struct Conversation {
    pub id: i64,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Message {
    pub role: String,
    pub content: String,
    /// The app in the picture sent with this message. The picture is never saved.
    pub looked_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Activity {
    pub id: i64,
    pub at: String,
    pub what: String,
    pub approved_by: String,
}

#[derive(Debug, Serialize)]
pub struct Memory {
    pub id: i64,
    pub what: String,
}

pub struct Store(Mutex<Connection>);

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        Self::prepare(Connection::open(path)?)
    }

    fn prepare(db: Connection) -> Result<Self> {
        // secure_delete overwrites deleted text instead of leaving it in the file.
        db.execute_batch("PRAGMA foreign_keys = ON; PRAGMA secure_delete = ON;")?;
        db.execute_batch(SCHEMA)?;
        Ok(Self(Mutex::new(db)))
    }

    fn db(&self) -> MutexGuard<'_, Connection> {
        self.0.lock().unwrap()
    }

    pub fn create_conversation(&self, first_message: &str) -> Result<i64> {
        let line = first_message.trim().lines().next().unwrap_or("").trim();
        let mut title: String = line.chars().take(48).collect();
        if line.chars().count() > 48 {
            title.push('…');
        }
        let db = self.db();
        db.execute("INSERT INTO conversations (title) VALUES (?1)", [title])?;
        Ok(db.last_insert_rowid())
    }

    pub fn conversations(&self) -> Result<Vec<Conversation>> {
        let db = self.db();
        let mut q =
            db.prepare("SELECT id, title FROM conversations ORDER BY updated_at DESC, id DESC")?;
        let rows = q.query_map([], |r| {
            Ok(Conversation {
                id: r.get(0)?,
                title: r.get(1)?,
            })
        })?;
        rows.collect()
    }

    pub fn title(&self, id: i64) -> Result<Option<String>> {
        self.db()
            .query_row("SELECT title FROM conversations WHERE id = ?1", [id], |r| {
                r.get(0)
            })
            .optional()
    }

    pub fn delete_conversation(&self, id: i64) -> Result<usize> {
        self.db()
            .execute("DELETE FROM conversations WHERE id = ?1", [id])
    }

    pub fn add_message(
        &self,
        conversation: i64,
        role: &str,
        content: &str,
        looked_at: Option<&str>,
    ) -> Result<()> {
        let db = self.db();
        db.execute(
            "INSERT INTO messages (conversation_id, role, content, looked_at) VALUES (?1, ?2, ?3, ?4)",
            params![conversation, role, content, looked_at],
        )?;
        db.execute(
            "UPDATE conversations SET updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id = ?1",
            [conversation],
        )?;
        Ok(())
    }

    /// The newest `limit` messages, oldest first.
    pub fn messages(&self, conversation: i64, limit: u32) -> Result<Vec<Message>> {
        let db = self.db();
        let mut q = db.prepare(
            "SELECT role, content, looked_at FROM (SELECT * FROM messages
             WHERE conversation_id = ?1 ORDER BY id DESC LIMIT ?2) ORDER BY id",
        )?;
        let rows = q.query_map(params![conversation, limit], |r| {
            Ok(Message {
                role: r.get(0)?,
                content: r.get(1)?,
                looked_at: r.get(2)?,
            })
        })?;
        rows.collect()
    }

    pub fn setting(&self, key: &str) -> Result<Option<String>> {
        self.db()
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| {
                r.get(0)
            })
            .optional()
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.db().execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            [key, value],
        )?;
        Ok(())
    }

    /// Records that something happened. Never pass message text in here.
    pub fn log(&self, what: &str, approved_by: &str) -> Result<()> {
        self.db().execute(
            "INSERT INTO activity (what, approved_by) VALUES (?1, ?2)",
            [what, approved_by],
        )?;
        Ok(())
    }

    pub fn activity(&self) -> Result<Vec<Activity>> {
        let db = self.db();
        let mut q = db
            .prepare("SELECT id, at, what, approved_by FROM activity ORDER BY id DESC LIMIT 200")?;
        let rows = q.query_map([], |r| {
            Ok(Activity {
                id: r.get(0)?,
                at: r.get(1)?,
                what: r.get(2)?,
                approved_by: r.get(3)?,
            })
        })?;
        rows.collect()
    }

    pub fn clear_activity(&self) -> Result<usize> {
        self.db().execute("DELETE FROM activity", [])
    }

    pub fn memories(&self) -> Result<Vec<Memory>> {
        let db = self.db();
        let mut q = db.prepare("SELECT id, what FROM memories ORDER BY id")?;
        let rows = q.query_map([], |r| {
            Ok(Memory {
                id: r.get(0)?,
                what: r.get(1)?,
            })
        })?;
        rows.collect()
    }

    pub fn add_memory(&self, what: &str) -> Result<()> {
        self.db()
            .execute("INSERT INTO memories (what) VALUES (?1)", [what])?;
        Ok(())
    }

    pub fn change_memory(&self, id: i64, what: &str) -> Result<()> {
        self.db().execute(
            "UPDATE memories SET what = ?2 WHERE id = ?1",
            params![id, what],
        )?;
        Ok(())
    }

    /// Forgets one thing, or everything.
    pub fn forget(&self, id: Option<i64>) -> Result<usize> {
        self.db()
            .execute("DELETE FROM memories WHERE ?1 IS NULL OR id = ?1", [id])
    }

    /// The person's own courses, newest first, each as JSON.
    pub fn courses(&self) -> Result<Vec<String>> {
        let db = self.db();
        let mut q = db.prepare("SELECT course FROM courses ORDER BY id DESC")?;
        let rows = q.query_map([], |r| r.get(0))?;
        rows.collect()
    }

    /// A number no course has ever had, so old progress never shows up in a new one.
    pub fn next_course(&self) -> Result<i64> {
        self.db().query_row(
            "SELECT 1 + COALESCE((SELECT seq FROM sqlite_sequence WHERE name = 'courses'), 0)",
            [],
            |r| r.get(0),
        )
    }

    pub fn add_course(&self, course: &str) -> Result<()> {
        self.db()
            .execute("INSERT INTO courses (course) VALUES (?1)", [course])?;
        Ok(())
    }

    /// Deletes a course together with its progress.
    pub fn delete_course(&self, id: &str) -> Result<()> {
        let db = self.db();
        db.execute(
            "DELETE FROM courses WHERE json_extract(course, '$.id') = ?1",
            [id],
        )?;
        db.execute("DELETE FROM learned WHERE course = ?1", [id])?;
        Ok(())
    }

    pub fn learned(&self, course: &str) -> Result<Vec<String>> {
        let db = self.db();
        let mut q = db.prepare("SELECT lesson FROM learned WHERE course = ?1")?;
        let rows = q.query_map([course], |r| r.get(0))?;
        rows.collect()
    }

    pub fn set_learned(&self, course: &str, lesson: &str, done: bool) -> Result<()> {
        let sql = if done {
            "INSERT OR IGNORE INTO learned (course, lesson) VALUES (?1, ?2)"
        } else {
            "DELETE FROM learned WHERE course = ?1 AND lesson = ?2"
        };
        self.db().execute(sql, [course, lesson])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> Store {
        Store::prepare(Connection::open_in_memory().unwrap()).unwrap()
    }

    #[test]
    fn forgets_one_thing_or_everything() {
        let s = store();
        for what in ["a", "b", "c"] {
            s.add_memory(what).unwrap();
        }
        let left =
            || -> Vec<String> { s.memories().unwrap().into_iter().map(|m| m.what).collect() };
        s.change_memory(1, "A").unwrap();
        s.forget(Some(2)).unwrap();
        assert_eq!(left(), ["A", "c"]);
        s.forget(None).unwrap();
        assert!(left().is_empty());
    }

    #[test]
    fn a_deleted_course_takes_its_progress_along() {
        let s = store();
        assert_eq!(s.next_course().unwrap(), 1);
        s.add_course(r#"{"id":"own-1"}"#).unwrap();
        s.set_learned("own-1", "Count", true).unwrap();
        s.set_learned("blender", "Save", true).unwrap();
        s.set_learned("blender", "Save", true).unwrap();
        s.delete_course("own-1").unwrap();
        assert!(s.courses().unwrap().is_empty() && s.learned("own-1").unwrap().is_empty());
        assert_eq!(s.learned("blender").unwrap(), ["Save"]);
        assert_eq!(s.next_course().unwrap(), 2);
    }

    #[test]
    fn keeps_messages_in_order_and_limits_to_the_newest() {
        let s = store();
        let c = s.create_conversation("Hello").unwrap();
        for i in 0..5 {
            s.add_message(c, "user", &i.to_string(), None).unwrap();
        }
        let got: Vec<_> = s
            .messages(c, 3)
            .unwrap()
            .into_iter()
            .map(|m| m.content)
            .collect();
        assert_eq!(got, ["2", "3", "4"]);
    }

    #[test]
    fn deleting_a_conversation_removes_its_messages_only() {
        let s = store();
        let (a, b) = (
            s.create_conversation("A").unwrap(),
            s.create_conversation("B").unwrap(),
        );
        s.add_message(a, "user", "secret", None).unwrap();
        s.add_message(b, "user", "keep", None).unwrap();
        assert_eq!(s.delete_conversation(a).unwrap(), 1);
        assert!(s.messages(a, 10).unwrap().is_empty());
        assert_eq!(s.messages(b, 10).unwrap().len(), 1);
    }

    #[test]
    fn long_titles_are_shortened_safely() {
        let s = store();
        let c = s.create_conversation(&"é".repeat(100)).unwrap();
        assert_eq!(s.title(c).unwrap().unwrap().chars().count(), 49);
    }

    #[test]
    fn settings_can_be_changed() {
        let s = store();
        assert_eq!(s.setting("model").unwrap(), None);
        s.set_setting("model", "a").unwrap();
        s.set_setting("model", "b").unwrap();
        assert_eq!(s.setting("model").unwrap().as_deref(), Some("b"));
    }
}
