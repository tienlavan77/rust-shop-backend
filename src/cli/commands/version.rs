/// Display application version.
pub fn execute() {
    println!("Webshop {}", env!("CARGO_PKG_VERSION"));
}
