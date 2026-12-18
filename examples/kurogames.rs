//! Windows: cargo run --example kurogames
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    println!("Launcher: {:?}", game_scanner::kurogames::executable());
    let games = game_scanner::kurogames::games()?;
    println!("{}", serde_json::to_string_pretty(&games)?);
    for game in games {
        let found = game_scanner::kurogames::find(&game.id)?;
        assert_eq!(found.path, game.path);
    }
    Ok(())
}
