use dashmap::DashMap;

#[derive(Debug, Default)]
pub struct Database {
    map: DashMap<String, String>,
}

impl Database {
    pub fn new() -> Self {
        Self {
            map: DashMap::new(),
        }
    }

    pub fn set(&self, key: String, value: String) {
        self.map.insert(key, value);
    }

    pub fn get(&self, key: &str) -> Option<String> {
        self.map.get(key).map(|v| v.clone())
    }

    pub fn delete(&self, key: &str) -> Option<String> {
        self.map.remove(key).map(|(_, v)| v)
    }
}
