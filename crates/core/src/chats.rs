//! Conversations with a model that are kept, the last one first. They never leave this PC by themselves.
use crate::llm::Turn;
use serde::{Deserialize, Serialize};

/// More than that nobody looks through.
pub const MOST: usize = 100;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Chat {
    /// From 1 on.
    pub id: u64,
    /// When something was said last, in local time.
    pub at: i64,
    /// What the model was told before the first question.
    pub head: String,
    pub turns: Vec<Turn>,
    pub picture: Option<String>,
    /// Whether it may offer to do something.
    pub hands: bool,
}
impl Chat {
    /// The first question, in one line.
    pub fn title(&self) -> String {
        let first = self.turns.iter().find(|t| t.mine).map_or("", |t| t.text.as_str());
        first.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(80).collect()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Chats {
    pub list: Vec<Chat>,
}
impl Chats {
    pub fn get(&self, id: u64) -> Option<&Chat> {
        self.list.iter().find(|c| c.id == id)
    }
    /// Keep how far a conversation has come. One without a number gets one, which is returned.
    pub fn put(&mut self, mut c: Chat) -> u64 {
        if c.id == 0 {
            c.id = self.list.iter().map(|c| c.id).max().unwrap_or(0) + 1;
        }
        let id = c.id;
        self.list.retain(|x| x.id != id);
        self.list.insert(0, c);
        self.list.truncate(MOST);
        id
    }
    pub fn drop(&mut self, id: u64) {
        self.list.retain(|c| c.id != id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn chat(id: u64, text: &str) -> Chat {
        Chat { id, turns: vec![Turn { mine: true, text: text.into() }], ..Default::default() }
    }
    #[test]
    fn the_last_one_comes_first() {
        let mut c = Chats::default();
        let (a, b) = (c.put(chat(0, "a")), c.put(chat(0, "b")));
        assert_eq!((a, b, c.list[0].id), (1, 2, 2));
        assert_eq!(c.put(chat(a, "a  again\nand more")), a);
        assert_eq!((c.list.len(), c.list[0].title().as_str()), (2, "a again and more"));
        c.drop(a);
        assert!(c.get(a).is_none() && c.get(b).is_some());
        (0..MOST + 5).for_each(|_| {
            c.put(chat(0, "x"));
        });
        assert!(c.list.len() == MOST && c.get(b).is_none());
    }
}
