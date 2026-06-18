use axum::{
    Router,
    extract::{Query, State},
    http::{StatusCode, header::HeaderMap},
    response::IntoResponse,
    routing::{get, post},
};
use log::info;
use query_string_builder::QueryString;
use rustlio::twilio::security;
use std::collections::{BTreeMap, HashMap};
use url::Url;

#[derive(Clone)]
pub struct AppState {
    pub external_url: String,
    pub validator: security::WebhookValidator,
}

impl AppState {
    fn new() -> Self {
        let auth_token = match dotenvy::var("TWILIO_AUTH_TOKEN") {
            Ok(value) => value,
            Err(error) => {
                panic!("Could not retrieve a Twilio Auth Token, because: {error:?}")
            }
        };

        let webhook_url = match dotenvy::var("EXTERNAL_URL") {
            Ok(value) => value,
            Err(error) => {
                panic!("Could not retrieve the application's external URL, because: {error:?}")
            }
        };

        AppState {
            external_url: webhook_url,
            validator: security::WebhookValidator { auth_token },
        }
    }

    /// Builds the externally (publicly) addressable URL of the application
    ///
    /// This function builds the application's public-facing URL, avoiding the need to do so in
    /// request handlers. It's rather simplistic in that it doesn't perform URL-encoding on the
    /// query parameters, and only performs simplistic checking on the path. However, for the sakes
    /// of a simplistic implementation, it does the job.
    fn build_external_url(&self, path: Option<&str>, params: &HashMap<String, String>) -> Url {
        let mut url = Url::parse(&self.external_url).expect("could not parse the provided URL");

        if path.is_some() {
            let query_path = path.unwrap_or_default();
            url.set_path(query_path);
        }

        if !params.is_empty() {
            let sorted_params = BTreeMap::from_iter(params);

            let mut qs = QueryString::new();
            for (key, value) in sorted_params {
                qs.push(key, value);
            }

            // Build and add the query string, minus the preceding ?
            url.set_query(Some(qs.to_string().as_str().trim_start_matches("?")));
        }

        url
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let app = Router::new()
        .route("/webhook", post(handle_post_webhook))
        .route("/webhook", get(handle_get_webhook))
        .method_not_allowed_fallback(handle_405)
        .fallback(handle_404)
        .with_state(AppState::new());

    // Start the app, listening, globally, on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app.into_make_service())
        .await
        .unwrap();
}

async fn handle_404() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, "nothing to see here")
}

async fn handle_405() -> impl IntoResponse {
    (
        StatusCode::METHOD_NOT_ALLOWED,
        "Method not allowed fallback",
    )
}

/// This parses the incoming webhook (request) and checks if it legitimately came from Twilio
///
/// It does this by using the 'X-Twilio-Signature' header, the app's external URL, and body,
/// creating a hash from it, then comparing it to the one that is contained in the
/// 'X-Twilio-Signature' header. If the two signatures/hashes match, the then the request came from
/// Twilio. If not, then it's considered to be forged.
async fn handle_post_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
    body: String,
) {
    // Attempt to retrieve the X-Twilio-Signature header
    let signature_header = match headers.get("X-Twilio-Signature") {
        Some(value) => value.to_str().unwrap(),
        None => panic!("Could not retrieve the X-Twilio-Signature"),
    };

    if state.validator.validate_body(
        &mut state.build_external_url(Some("webhook"), &params),
        signature_header,
        body.as_bytes(),
    ) {
        info!("Request was VALID");
    } else {
        info!("Request was INVALID");
    }
}

/// This parses the incoming webhook (request) and checks if it legitimately came from Twilio
///
/// It does this by using the 'X-Twilio-Signature' header, the app's external URL, and body,
/// creating a hash from it, then comparing it to the one that is contained in the
/// 'X-Twilio-Signature' header. If the two signatures/hashes match, the then the request came from
/// Twilio. If not, then it's considered to be forged.
async fn handle_get_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) {
    let signature_header = match headers.get("X-Twilio-Signature") {
        Some(value) => value.to_str().unwrap(),
        None => panic!("Could not retrieve the X-Twilio-Signature"),
    };

    if state.validator.validate(
        &mut state.build_external_url(Some("webhook"), &params),
        &HashMap::new(),
        signature_header,
    ) {
        info!("Request was VALID");
    } else {
        info!("Request was INVALID");
    }
}
