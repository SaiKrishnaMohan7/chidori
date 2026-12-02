use std::collections::HashMap;

use bytes::Bytes;

use crate::value::Value;

#[derive(Debug, Default)]
pub struct Db {
    entries: HashMap<Bytes, Value>,
}

impl Db {
    pub fn get(&self, key: &[u8]) -> Option<&Value> {
        self.entries.get(key)
    }

    pub fn get_mut(&mut self, key: &[u8]) -> Option<&mut Value> {
        self.entries.get_mut(key)
    }

    pub fn set(&mut self, key: Bytes, value: Value) {
        self.entries.insert(key, value);
    }

    pub fn remove(&mut self, key: &[u8]) -> Option<Value> {
        self.entries.remove(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_then_get() {
        let mut db = Db::default();
        db.set(Bytes::from("k"), Value::Str(Bytes::from("v")));
        match db.get(b"k") {
            Some(Value::Str(v)) => assert_eq!(v, "v"),
            other => panic!("unexpected: {other:?}"),
        }

        assert!(db.remove(b"k").is_some());
        assert!(db.get(b"k").is_none());
    }
}
