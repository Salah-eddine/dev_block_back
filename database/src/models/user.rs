use crate::establish_connection;
use crate::schema::users;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Queryable, Serialize, Deserialize, Debug)]
#[diesel(table_name = users)]
pub struct User {
    pub id: i32,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub created_at: Option<chrono::NaiveDateTime>,
}
#[derive(Insertable)]
#[diesel(table_name = users)]
pub struct NewUser {
    pub username: String,
    pub email: String,
    pub password_hash: String,
}
impl User {
    pub fn new(
        username: &str,
        email: &str,
        password_hash: &str,
    ) -> Result<User, diesel::result::Error> {
        let mut conn = establish_connection();
        let new_user = NewUser {
            username: username.to_string(),
            email: email.to_string(),
            password_hash: password_hash.to_string(),
        };

        diesel::insert_into(users::table)
            .values(&new_user)
            .get_result(&mut conn)
    }

    pub fn find_by_email(email: &str) -> Result<User, diesel::result::Error> {
        let mut conn = establish_connection();
        users::table
            .filter(users::email.eq(email))
            .first::<User>(&mut conn)
    }
}
