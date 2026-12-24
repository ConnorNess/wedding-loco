use loco_rs::cli;
use wedding_loco::app::App;

#[tokio::main]
async fn main() -> loco_rs::Result<()> {
    cli::main::<App, migration::Migrator>().await
}
