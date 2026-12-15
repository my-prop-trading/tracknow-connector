use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct PostbackParams<'a> {
    pub click_id: &'a str,
    pub campaign_id: &'a str,
    pub order_id: &'a str,
    pub amount: &'a str,
    pub currency: &'a str,
    pub coupon: Option<&'a str>,
    pub new_customer: bool,
    pub first_name: &'a str,
    pub last_name: &'a str,
    pub email: &'a str,
    pub phone: &'a str,
}

#[derive(Deserialize, Debug)]
pub struct PostbackResponse {
    pub message: Option<String>,
    pub id: Option<String>,
    pub success: bool,
}

/// Conversion status in the TrackNow API v2 (ConversionStatusEnum)
#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConversionStatus {
    Approved,
    Hold,
    Pending,
    Denied,
}
