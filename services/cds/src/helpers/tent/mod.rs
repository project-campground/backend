pub trait DatabaseType {
    fn from_database(value: &str) -> &str;
    fn to_database(value: &str) -> &str;
}

macro_rules! database_type {
    (enum $id: ident { $($field: ident => ($name: expr, $value: expr)),+ }) => {
        pub struct $id {}
        impl $id {
            $(
                pub const $field: &str = $name;
            )+
        }
        impl $crate::helpers::tent::DatabaseType for $id {
            fn from_database(value: &str) -> &str {
                match value {
                    $($value => $id::$field,)+
                    value => value,
                }
            }
            fn to_database(value: &str) -> &str {
                match value {
                    $($id::$field => $value,)+
                    value => value,
                }
            }
        }
    };
}

database_type! {
    enum TentType {
        CATEGORY => ("chat.campground.tent.category", "\x01"),
        TEXT => ("chat.campground.tent.text", "\x02")
    }
}
database_type! {
    enum RecordCollection {
        MESSAGE => ("chat.campground.text.message", "\x01")
    }
}

#[cfg(test)]
mod tests {
    use crate::helpers::tent::{DatabaseType, RecordCollection, TentType};

    #[test]
    fn test_type_converts_from_db_value() {
        assert_eq!(
            TentType::from_database("\x01"),
            "chat.campground.tent.category"
        );
        assert_eq!(
            RecordCollection::from_database("\x01"),
            "chat.campground.text.message"
        );
    }
    #[test]
    fn test_type_converts_to_db_value() {
        assert_eq!(
            "chat.campground.tent.category",
            TentType::to_database("\x01"),
        );
        assert_eq!(
            "chat.campground.text.message",
            RecordCollection::to_database("\x01"),
        );
    }
}
