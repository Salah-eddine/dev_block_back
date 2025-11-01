use crate::controllers::model::{Claims, CreateUser, Credentials, JwtToken, UserError};
use bcrypt::{DEFAULT_COST, hash, verify};
use chrono::{Duration, Utc};
use database::models::user::User;
use dotenv::dotenv;

pub fn hash_password(password: &str) -> String {
    hash(password, DEFAULT_COST).unwrap()
}

pub fn verify_password(password: &str, hashed: &str) -> bool {
    verify(password, hashed).unwrap()
}

pub fn sign_in(credentials: Credentials) -> Result<String, UserError> {
    println!("Signing in user: {:?}", credentials.email);
    let user = match User::find_by_email(&credentials.email) {
        Ok(user) => user,
        Err(_) => return Err(UserError::CredentialsInvalid),
    };
    let is_valid = verify_password(&credentials.password, &user.password_hash);
    let expiration = Utc::now()
        .checked_add_signed(Duration::hours(1))
        .expect("valid timestamp")
        .timestamp() as usize;

    match is_valid {
        true => match generate_token(&user.id.to_string(), expiration) {
            Ok(token) => Ok(token.value().to_string()),
            Err(_) => Err(UserError::DatabaseError),
        },
        false => Err(UserError::CredentialsInvalid),
    }
}
pub fn generate_token(
    user_id: &str,
    expiration: usize,
) -> Result<JwtToken, jsonwebtoken::errors::Error> {
    dotenv().ok();
    let secret = std::env::var("SUPER_SECRET_KEY").expect("SUPER_SECRET_KEY must be set");
    use jsonwebtoken::{EncodingKey, Header, encode};
    let claims = Claims {
        sub: user_id.to_owned(),
        exp: expiration,
    };
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_ref()),
    )
    .expect("Token generation failed");
    Ok(JwtToken::new(token))
}

pub fn sign_up_user(username: &str, password: &str, email: &str) -> Result<(), UserError> {
    let hashed_password = hash_password(password);
    let user = CreateUser::new(username, &hashed_password, email).unwrap();
    match database::models::user::User::new(
        user.username.0.as_str(),
        user.email.0.as_str(),
        &user.password.0.as_str(),
    ) {
        Ok(_) => (),
        Err(e) => match e {
            diesel::result::Error::DatabaseError(
                diesel::result::DatabaseErrorKind::UniqueViolation,
                info,
            ) => match info.constraint_name() {
                Some("users_username_key") => return Err(UserError::UsernameTaken),
                Some("users_email_key") => return Err(UserError::EmailTaken),
                _ => return Err(UserError::DatabaseError),
            },
            _ => return Err(UserError::DatabaseError),
        },
    }
    Ok(())
}
