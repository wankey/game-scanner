//! Windows: cargo run --example hypergryph
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    println!("Launcher: {:?}", game_scanner::hypergryph::executable());
    let games = game_scanner::hypergryph::games()?;
    println!("{}", serde_json::to_string_pretty(&games)?);
    for game in games {
        let found = game_scanner::hypergryph::find(&game.id)?;
        assert_eq!(found.path, game.path);
    }
    Ok(())
}
