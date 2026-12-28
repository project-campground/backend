mod query;
mod standard;

pub mod cds {
    pub use super::query::PermissionedRole;
    pub use super::standard::cds::*;
}
