pub struct TentType {}
impl TentType {
    pub const CATEGORY: &str = "chat.campground.tent.category";
    pub const TEXT: &str = "chat.campground.tent.text";
    pub const DB_CATEGORY: &str = "\x01";
    pub const DB_TEXT: &str = "\x02";

    pub fn from_database(value: &str) -> &str {
        match value {
            TentType::DB_CATEGORY => TentType::CATEGORY,
            TentType::DB_TEXT => TentType::TEXT,
            value => value,
        }
    }
    pub fn to_database(value: &str) -> &str {
        match value {
            TentType::CATEGORY => TentType::DB_CATEGORY,
            TentType::TEXT => TentType::DB_TEXT,
            value => value,
        }
    }
}
