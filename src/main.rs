use macroquad::prelude::*;
mod engine;

#[macroquad::main("Space Life")]
async fn main() {
    loop {
        clear_background(BLACK);
        next_frame().await
    }
}
