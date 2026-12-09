use super::Lua;

impl Lua {
    pub fn push_optional(&mut self, value: Option<&str>) {
        match value {
            Some(value) => self.push_str(value),
            None => self.push_nil(),
        }
    }
}
