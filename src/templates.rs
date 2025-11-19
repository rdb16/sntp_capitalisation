use askama_axum::Template;

#[derive(Template)]
#[template(path = "index.html")]
pub struct HomeTemplate {
    pub title: String,
}
