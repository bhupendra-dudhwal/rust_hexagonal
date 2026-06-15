use rust_hexagonal::bootstrap::builder::AppBuilder;

#[tokio::main]

async fn main() -> anyhow::Result<()> {
    AppBuilder::new().build().await?.run().await
}
