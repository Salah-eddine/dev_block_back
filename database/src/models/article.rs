use crate::establish_connection;
use crate::schema::articles;
use diesel::prelude::*;

#[derive(Queryable, Selectable, Debug)]
#[diesel(table_name = articles)]
pub struct Article {
    pub id: i32,
    pub title: String,
    pub content: String,
    pub image_url: Option<String>,
    pub author_id: i32,
    pub excerpt: String,
    pub read_time: i32,
    pub created_at: Option<chrono::NaiveDateTime>,
    pub updated_at: Option<chrono::NaiveDateTime>,
}

#[derive(Insertable)]
#[diesel(table_name = articles)]
pub struct NewArticle {
    pub title: String,
    pub content: String,
    pub image_url: Option<String>,
    pub author_id: i32,
    pub excerpt: String,
    pub read_time: i32,
}

impl Article {
    pub fn new(
        title: &str,
        content: &str,
        image_url: Option<&str>,
        author_id: i32,
        excerpt: &str,
        read_time: i32,
    ) -> Result<Article, diesel::result::Error> {
        let mut conn = establish_connection();
        let new_article = NewArticle {
            title: title.to_string(),
            content: content.to_string(),
            image_url: image_url.map(|s| s.to_string()),
            author_id,
            excerpt: excerpt.to_string(),
            read_time,
        };

        diesel::insert_into(articles::table)
            .values(&new_article)
            .get_result(&mut conn)
    }
}
