use axum::response::Html;
use loco_rs::prelude::*;

#[debug_handler]
async fn index() -> Html<&'static str> {
    Html(include_str!("../views/home.html"))
}

pub fn routes() -> Routes {
    Routes::new().add("/", get(index))
}
