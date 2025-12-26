//! Example library demonstrating coding standards.

/// Runs the example application.
///
/// # Errors
///
/// Returns an error if something unexpected happens during startup.
pub fn run() -> anyhow::Result<()> {
    println!("Hello from the coding standards example!");
    Ok(())
}
