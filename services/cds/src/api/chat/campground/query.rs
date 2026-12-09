#[derive(FromForm)]
pub struct CampsiteItemListQuery<'a> {
    #[field(default = 50, validate = range(1..=100).or_else(msg!("Expected the limit to be between (and including) 1 and 100")))]
    pub limit: i64,
    #[field(default = 0, validate = range(0..).or_else(msg!("Expected offset to be non-negative")))]
    pub offset: i64,
    pub campsite_id: &'a str,
}
