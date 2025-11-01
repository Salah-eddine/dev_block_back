use serde::{Deserialize, Serialize};
use thiserror::Error;

use database::models::{article::Article, user};

#[derive(Deserialize)]
pub struct CreateArticle {
    pub title: String,
    pub content: String,
    pub author_id: i32,
    pub image_url: Option<String>,
    pub excerpt: String,
    pub read_time: i32,
}

#[derive(Serialize)]
pub struct CreatedArticle {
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

#[derive(Debug, Error)]
pub enum ArticleError {
    // #[error("validation error: {0}")]
    // Validation(String),
    #[error("database error")]
    DatabaseError,
}

pub fn new_article(article: CreateArticle, user_id: &str) -> Result<CreatedArticle, ArticleError> {
    let article = Article::new(
        &article.title,
        &article.content,
        article.image_url.as_deref(),
        user_id.parse::<i32>().unwrap(),
        &article.excerpt,
        article.read_time,
    )
    .map_err(|_| ArticleError::DatabaseError)?;

    Ok(article.into())
}

impl From<Article> for CreatedArticle {
    fn from(article: Article) -> Self {
        CreatedArticle {
            id: article.id,
            title: article.title,
            content: article.content,
            image_url: article.image_url,
            author_id: article.author_id,
            excerpt: article.excerpt,
            read_time: article.read_time,
            created_at: article.created_at,
            updated_at: article.updated_at,
        }
    }
}
