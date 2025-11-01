use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum UserError {
    #[error("validation error: {0}")]
    Validation(String),
    #[error("email already taken")]
    EmailTaken,
    #[error("Username already taken")]
    UsernameTaken,
    #[error("database error")]
    DatabaseError,
    #[error("Username or Password incorrect")]
    CredentialsInvalid,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateUser {
    pub username: Username,
    pub password: Password,
    pub email: Email,
}

#[derive(Serialize)]
pub struct JwtToken(String);

impl JwtToken {
    pub fn new(token: String) -> Self {
        Self(token)
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

#[derive(Deserialize)]
pub struct Credentials {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Username(pub String);
#[derive(Debug, Serialize, Deserialize)]
pub struct Password(pub String);
#[derive(Debug, Serialize, Deserialize)]
pub struct Email(pub String);

impl Username {
    pub fn parse(s: &str) -> Result<Self, UserError> {
        if s.len() < 3 {
            return Err(UserError::Validation(
                "Username must be at least 3 characters long".into(),
            ));
        }
        Ok(Username(s.to_string()))
    }
}

impl Password {
    pub fn parse(a: &str) -> Result<Self, UserError> {
        println!("Validating password: {:?}", a);
        let s = a.trim();
        if s.len() < 8 || !s.chars().any(|c| c.is_numeric()) || !s.chars().any(|c| c.is_uppercase())
        {
            return Err(UserError::Validation("Password must be at least 8 characters long, contain 1 numeric caracter and 1 uppercase".into()));
        }
        Ok(Password(s.to_string()))
    }
}

impl Email {
    pub fn parse(s: &str) -> Result<Self, UserError> {
        if !s.contains('@') {
            return Err(UserError::Validation("Invalid email format".into()));
        }
        Ok(Email(s.to_string()))
    }
}

impl CreateUser {
    pub fn new(username: &str, password: &str, email: &str) -> Result<Self, UserError> {
        Ok(CreateUser {
            username: Username::parse(username)?,
            password: Password::parse(password)?,
            email: Email::parse(email)?,
        })
    }
}
