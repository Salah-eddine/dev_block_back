diesel::table! {
    articles (id) {
        id -> Int4,
        #[max_length = 255]
        title -> Varchar,
        content -> Text,
        #[max_length = 512]
        image_url -> Nullable<Varchar>,
        author_id -> Int4,
        excerpt -> Text,
        read_time -> Int4,
        created_at -> Nullable<Timestamp>,
        updated_at -> Nullable<Timestamp>,
    }
}

diesel::table! {
    users (id) {
        id -> Int4,
        #[max_length = 50]
        username -> Varchar,
        #[max_length = 100]
        email -> Varchar,
        #[max_length = 255]
        password_hash -> Varchar,
        created_at -> Nullable<Timestamp>,
    }
}

diesel::joinable!(articles -> users (author_id));

diesel::allow_tables_to_appear_in_same_query!(articles, users,);
