#[tokio::main]
async fn main() {
    if let Err(error) = webshop::bootstrap::startup::run().await {
        eprintln!("Webshop Server failed: {error}");
        std::process::exit(1);
    }
}
