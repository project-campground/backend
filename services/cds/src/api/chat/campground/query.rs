use uuid::Uuid;

#[derive(FromForm)]
pub struct CampsiteItemListQuery<'a> {
    #[field(default = 50, validate = range(1..=100).or_else(msg!("Expected the limit to be between (and including) 1 and 100")))]
    pub limit: i64,
    #[field(default = 0, validate = range(0..).or_else(msg!("Expected offset to be non-negative")))]
    pub offset: i64,
    pub campsite: &'a str,
}

#[derive(FromForm)]
pub struct TentReferenceQuery<'a> {
    #[field(validate = len(3..=32).or_else(msg!("Tent keys can only be strings length of 3 to 48 symbols")))]
    pub tent: &'a str,
    pub campsite: &'a str,
}

#[derive(FromForm)]
pub struct BonfireReferenceQuery<'a> {
    #[field(validate = len(13..=13).or_else(msg!("Bonfire IDs can only be strings length of 13 symbols")))]
    pub bonfire: &'a str,
    pub campsite: &'a str,
}

#[derive(FromForm)]
pub struct RoleReferenceQuery<'a> {
    pub role: Uuid,
    pub campsite: &'a str,
}
