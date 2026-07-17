use macroquad::{
    prelude::*,
    miniquad::window::screen_size,
    color::Color,
    audio::{
        load_sound,
        play_sound,
        PlaySoundParams
    }
};
use std::path;
mod engine;

const TIME_TARGET: f32 = 1.0 / 60.0;
#[macroquad::main("Space Life")]
async fn main() {
    let (mut asteroids, mut player, mut last_deltatimes) = engine::core::init();
    let mut scr_sz: (f32, f32);
    let mut average_deltatime: f32 = 0.0;
    let cursor_color = Color::from_rgba(255, 255, 255, 128);
    let bgm = load_sound(
        path::Path::new("assets").join("music").join("Thrive Adrift.ogg").to_str().unwrap()
    ).await.unwrap();
    play_sound(
        &bgm,
        PlaySoundParams { looped: true, volume: 3.0 }
    );
    let mut time_counter: f32 = 0.0;
    let mut mouse_pos = (0.0, 0.0);
    scr_sz = screen_size();
    loop {
        time_counter += get_frame_time();
        if time_counter >= 0.1 {time_counter = 0.1}
        while time_counter >= TIME_TARGET {
            scr_sz = screen_size();
            player.draw_pos = (scr_sz.0 / 2.0, scr_sz.1 / 2.0);
            player.update();
            mouse_pos = mouse_position();
            player.rotation = engine::calc::angle_from_points(
                (player.draw_pos.0, player.draw_pos.1), 
                (mouse_pos.0, mouse_pos.1)
            );
            clear_background(BLACK);
            if player.mining {draw_line(
                player.draw_pos.0,
                player.draw_pos.1,
                mouse_pos.0,
                mouse_pos.1,
                3.0,
                RED
                )}
            draw_poly(
                player.draw_pos.0,
                player.draw_pos.1,
                3,
                player.size,
                player.rotation,
                WHITE
            );
            if player.level > 4 {draw_poly(
                player.draw_pos.0,
                player.draw_pos.1,
                3,
                player.size / 2.0,
                player.rotation + 180.0,
                YELLOW
            )}
            if engine::calc::distance_squared(
            player.draw_pos,
            mouse_pos
            ) < 80000.0 + std::f32::EPSILON
            && is_mouse_button_down(MouseButton::Left) {
                player.mining = true
            } else {player.mining = false}
            for asteroid in &mut asteroids {
                asteroid.update_draw_pos(&player);
                draw_circle(
                    asteroid.draw_pos.0,
                    asteroid.draw_pos.1,
                    asteroid.size,
                    asteroid.color
                );
                if player.mining && engine::calc::circle_colision(
                    mouse_pos,
                    3.0,
                    asteroid.draw_pos,
                    asteroid.size
                ) { player.mine(asteroid) }
            }
            asteroids.retain(|asteroid| asteroid.ores > 0 && asteroid.size > (5.0 - std::f32::EPSILON));
            if asteroids.len() >= 11 {
                for asteroid in engine::core::make_asteroids(12 - (asteroids.len() as u8), scr_sz, &player) {
                    asteroids.push(asteroid)
                }
            }
            time_counter -= TIME_TARGET
        }
        let deltatime: f32 = get_frame_time();
        last_deltatimes.push(deltatime);
        if last_deltatimes.len() > 4 {
            for deltatime in &last_deltatimes {
                average_deltatime += deltatime
            }
            average_deltatime /= last_deltatimes.len() as f32;
            last_deltatimes = vec![]
        }
        for asteroid in &asteroids {
            let dx = asteroid.pos.0 - player.pos.0;
            let dy = asteroid.pos.1 - player.pos.1;
            let sensor_x = player.draw_pos.0 + (dx * 0.35);
            let sensor_y = player.draw_pos.1 + (dy * 0.35);
            draw_circle(sensor_x, sensor_y, 4.0, Color::from_rgba(255, 255, 0, 128))
        }
        println!("Deltatime before draw: {}", average_deltatime);
        draw_text(format!("Pos: {}, {}", player.pos.0, - player.pos.1), 0.0, scr_sz.1 - 10.0, 20.0, WHITE);
        draw_text(format!("XP: {}", player.xp), scr_sz.0 - 100.0, 25.0, 25.0, WHITE);
        draw_text(format!("Level: {}", player.level), scr_sz.0 - 100.0, 50.0, 25.0, WHITE);
        draw_text(format!("FPS: {}", 1.0 / average_deltatime), 25.0, 25.0, 25.0, WHITE);
        draw_circle(mouse_pos.0, mouse_pos.1, 3.0, cursor_color);
        if macroquad::input::is_quit_requested() {
            engine::core::quit(&player)
        }
        next_frame().await
    }
}
