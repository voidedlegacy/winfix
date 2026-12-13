fn main() {
    println!(
        "winfix v{} running on {}",
        env!("CARGO_PKG_VERSION"),
        winfix_core::target_os()
    );
}
