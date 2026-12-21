fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!(
        "{}",
        serde_json::to_string_pretty(&solidcraft_electronics_assets::manifest()?)?
    );
    Ok(())
}
