mod game;
use game::{Game, Renderer};


fn main() {
    let mut game: Game = Game::from_random(179, 87, 0.5);
    game.start(10, Renderer::Dirty, 1000);
}
