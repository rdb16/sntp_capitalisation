use axum::{
    extract::State,
    response::IntoResponse,
};
use sqlx::PgPool;
use crate::templates::HomeTemplate;

pub async fn home(State(_pool): State<PgPool>) -> impl IntoResponse {
    // In a real app, we might fetch data from the pool here
    let template = HomeTemplate {
        title: "SNTP Capitalisation".to_string(),
    };
    template
}
