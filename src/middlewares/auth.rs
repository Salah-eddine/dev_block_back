use axum::{extract::Request, middleware::Next, response::IntoResponse};
use dotenv::dotenv;
use hyper::StatusCode;
use jsonwebtoken::{DecodingKey, Validation, decode};

use crate::controllers::model::Claims;

pub async fn authentication(mut request: Request, next: Next) -> impl IntoResponse {
    dotenv().ok();
    let secret = std::env::var("SUPER_SECRET_KEY").expect("SUPER_SECRET_KEY must be set");
    match request.headers().get("Authorization") {
        None => {
            return (StatusCode::UNAUTHORIZED, "Unauthorized").into_response();
        }
        Some(header_value) => {
            let token = header_value.to_str().unwrap();
            let token = token.strip_prefix("Bearer ").unwrap_or(token);
            match decode(
                token,
                &DecodingKey::from_secret(secret.as_bytes()),
                &Validation::default(),
            ) {
                Ok(token_data) => {
                    let claims: Claims = token_data.claims;
                    let user_id = claims.sub;
                    request.extensions_mut().insert(user_id);
                    let req = next.run(request).await;
                    req
                }
                Err(_) => {
                    return (StatusCode::UNAUTHORIZED, "Unauthorized").into_response();
                }
            }
        }
    }
}
