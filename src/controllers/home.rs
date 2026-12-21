use loco_rs::prelude::*;

#[debug_handler]
async fn index() -> &'static str {
    "Hello, World!"
}

pub fn routes() -> Routes {
    Routes::new().add("/", get(index))
}
