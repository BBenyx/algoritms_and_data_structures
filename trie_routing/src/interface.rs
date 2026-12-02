#[derive(Debug)]
pub struct Interface {
    pub name: String,
}

impl Interface {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
        }
    }
}
