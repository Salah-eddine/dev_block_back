use axum::{
    Extension, Json, Router,
    middleware::from_fn,
    response::IntoResponse,
    routing::{get, post},
};
mod controllers;
mod middlewares;
use controllers::model::CreateUser;
use controllers::users::{generate_token, hash_password, sign_up_user, verify_password};
use hyper::StatusCode;

use crate::controllers::{
    articles::{CreateArticle, CreatedArticle, new_article},
    model::Credentials,
    users::sign_in,
};

use crate::middlewares::auth::authentication;

#[tokio::main]
async fn main() {
    let public_routes = Router::new()
        .route("/signup", post(sign_up))
        .route("/signin", post(sign_in_user));

    let protected_routes = Router::new()
        .route("/", get(hello_world))
        .route("/article", post(create_article))
        .layer(from_fn(authentication)); // ✅ applies only to these routes

    let app = Router::new()
        .nest("/api", protected_routes)
        .nest("/auth", public_routes);
    // .route("/article/:id", get(get_article));

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Listening on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}

async fn sign_up(Json(payload): Json<CreateUser>) -> impl IntoResponse {
    println!("Signup payload: {:?}", payload);
    match sign_up_user(
        payload.username.0.as_str(),
        payload.password.0.as_str(),
        payload.email.0.as_str(),
    ) {
        Ok(_) => (StatusCode::OK, "Your count has been created successfully!").into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, Json(format!("Error: {}", e))).into_response(),
    }
}

async fn sign_in_user(Json(payload): Json<Credentials>) -> impl IntoResponse {
    let token = sign_in(payload);
    match token {
        Ok(t) => (StatusCode::OK, Json(t)).into_response(),
        Err(e) => (StatusCode::FORBIDDEN, Json(format!("Error: {}", e))).into_response(),
    }
}

async fn create_article(
    Extension(user_id): Extension<String>,
    Json(payload): Json<CreateArticle>,
) -> impl IntoResponse {
    match new_article(payload, &user_id) {
        Err(e) => {
            return (StatusCode::BAD_REQUEST, Json(format!("Error: {}", e))).into_response();
        }
        Ok(art) => return (StatusCode::CREATED, Json(art)).into_response(),
    }
}

async fn hello_world(Extension(user_id): Extension<String>) -> String {
    let res = format!("Authenticated user ID: {}", user_id);
    res
}
