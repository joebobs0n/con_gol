mod game;
use game::{Game, Renderer};
mod actors;
use actors::patterns::*;


fn main() {
    // let mut game: Game = Game::new(179, 87);
    // let mut game: Game = Game::from_random(179, 87, 0.5);
    let mut game: Game = Game::new(50, 30);
    game.place_actor((10,  1), LWSS);
    game.place_actor((10, 11), MWSS);
    game.place_actor((10, 21), HWSS);

    // println!("{}", game);
    game.start(50, Renderer::Full, 100);
}
