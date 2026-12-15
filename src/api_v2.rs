//! TrackNow Admin Public API v2 (https://apiv2.tracknow.io/docs/api): authenticated with an API key
//! from the TrackNow admin portal (Settings → API Keys), sent as a Bearer token.

use serde::{Deserialize, Serialize};

use crate::model::ConversionStatus;

pub struct TracknowApiV2Client {
    base_url: String,
    api_key: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UpdateConversionQuery<'a> {
    order_id: &'a str,
    campaign_id: i32,
    status: ConversionStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    comment: Option<&'a str>,
}

/// Outcome of `update_conversion` that TrackNow answered with a known status.
#[derive(Debug, Clone, PartialEq)]
pub enum UpdateConversionResult {
    /// 202: the conversion was updated
    Updated,
    /// 404: there is no conversion with this order id in the campaign
    NotFound,
}

impl TracknowApiV2Client {
    pub fn new(base_url: impl Into<String>, api_key: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            api_key: api_key.into(),
        }
    }

    /// `PUT /api/v2/conversions`: sets the status of the conversion of `order_id` in `campaign_id`.
    /// Err = unauthorized (401), any other status, or no response.
    pub async fn update_conversion(
        &self,
        order_id: &str,
        campaign_id: i32,
        status: ConversionStatus,
        comment: Option<&str>,
    ) -> Result<UpdateConversionResult, String> {
        let query = serde_urlencoded::to_string(UpdateConversionQuery {
            order_id,
            campaign_id,
            status,
            comment,
        })
        .map_err(|err| format!("Failed to encode the query: {err}"))?;
        let url = format!("{}/api/v2/conversions?{}", self.base_url, query);

        let response = flurl::FlUrl::new(&url)
            .with_header("Authorization", format!("Bearer {}", self.api_key))
            // The request has no body; without an explicit length some proxies answer 411
            .with_header("Content-Length", "0")
            .put(flurl::body::FlUrlBody::Empty)
            .await
            .map_err(|err| format!("TrackNow request failed: {err:?}"))?;

        let status_code = response.get_status_code();
        let body = response
            .receive_body()
            .await
            .map(|bytes| String::from_utf8_lossy(&bytes).to_string())
            .unwrap_or_default();

        update_conversion_result(status_code, &body)
    }
}

/// TrackNow error body (`Response` in the API spec): `{"error": true, "message": "..."}`
#[derive(Deserialize)]
struct ErrorBody {
    #[serde(default)]
    error: bool,
}

fn update_conversion_result(status_code: u16, body: &str) -> Result<UpdateConversionResult, String> {
    match status_code {
        200..=299 => Ok(UpdateConversionResult::Updated),
        // Only TrackNow's own "Conversion not found" answer: a 404 of a wrong URL (another body)
        // must not read as "nothing to deny"
        404 if serde_json::from_str::<ErrorBody>(body).is_ok_and(|body| body.error) => {
            Ok(UpdateConversionResult::NotFound)
        }
        401 | 403 => Err(format!("TrackNow unauthorized ({status_code}): {body}")),
        _ => Err(format!("TrackNow answered {status_code}: {body}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_is_camel_case_and_encoded() {
        let query = serde_urlencoded::to_string(UpdateConversionQuery {
            order_id: "1bbaeeba-4b11",
            campaign_id: 7,
            status: ConversionStatus::Denied,
            comment: Some("Refund by a@b.com: duplicate & late"),
        })
        .unwrap();
        assert_eq!(
            query,
            "orderId=1bbaeeba-4b11&campaignId=7&status=DENIED&comment=Refund+by+a%40b.com%3A+duplicate+%26+late"
        );

        let query = serde_urlencoded::to_string(UpdateConversionQuery {
            order_id: "o1",
            campaign_id: 7,
            status: ConversionStatus::Denied,
            comment: None,
        })
        .unwrap();
        assert_eq!(query, "orderId=o1&campaignId=7&status=DENIED");
    }

    #[test]
    fn statuses_map_to_results() {
        assert_eq!(update_conversion_result(202, ""), Ok(UpdateConversionResult::Updated));
        assert_eq!(
            update_conversion_result(404, r#"{"error":true,"message":"Conversion not found"}"#),
            Ok(UpdateConversionResult::NotFound)
        );
        // A 404 that is not TrackNow's answer (wrong URL, proxy page) is an error
        assert!(update_conversion_result(404, "<html>Whitelabel Error Page</html>").is_err());
        assert!(update_conversion_result(404, "").is_err());
        assert!(update_conversion_result(401, "Unauthorized").is_err());
        assert!(update_conversion_result(500, "").is_err());
    }
}
