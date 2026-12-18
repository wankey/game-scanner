use game_scanner::standalone;

fn main() {
    match standalone::games() {
        Ok(games) => println!("games: {games:#?}"),
        Err(error) => eprintln!("games error: {error}"),
    }
}
