// CORE FUNCTIONS
use macroquad::{prelude::*, miniquad::window::screen_size, rand::gen_range, color};
use super::structs::{Asteroid, Player};
use std::{f32::EPSILON, fs::OpenOptions, io::Write, path};

pub fn init() -> (Vec<Asteroid>, Player, Vec<f32>) {
    show_mouse(false);
    let scr_sz: (f32, f32) = screen_size();
    let player: Player = Player {
        draw_pos: (scr_sz.0 / 2.0, scr_sz.1 / 2.0),
        pos: (0.0, 0.0),
        speed: 1.0,
        size: 10.0,
        xp: 0,
        level: 1,
        mining: false,
        mining_spd: 1,
        rotation: 0.0
    };
    let seed = macroquad::miniquad::date::now() as u64;
    macroquad::input::prevent_quit();
    rand::srand(seed);
    (make_asteroids(12, scr_sz, &player ), player, vec![])
}

pub fn make_asteroids(amount: u8, scr_sz: (f32, f32), player: &Player) -> Vec<Asteroid> {
    let mut asteroids: Vec<Asteroid> = Vec::new();
    let player_progress_offset: u16 = ((player.level as u16) - 1) * 10;
    for _ in 1..=amount {
        let asteroid_pos: (f32, f32) = (
            gen_range(-scr_sz.0, 2.0 * scr_sz.0 + EPSILON + player.pos.1),
            gen_range(-scr_sz.1 , 2.0 * scr_sz.1 + EPSILON + player.pos.1)
        );
        let asteroid_size: f32 = gen_range(10.0 + player_progress_offset as f32, 25.0 + player_progress_offset as f32 + EPSILON);
        let asteroid_ores: u16 = gen_range(1 + player_progress_offset, 31 + player_progress_offset);
        let asteroid_color = color::Color::from_rgba(
            gen_range(0, 256) as u8,
            gen_range(0, 256) as u8,
            gen_range(0, 200),
            255
        );
        let asteroid: Asteroid = Asteroid {
            draw_pos: asteroid_pos,
            pos: asteroid_pos,
            size: asteroid_size,
            color: asteroid_color,
            ores: asteroid_ores
        };
        asteroids.push(asteroid)
    }
    return asteroids
}

pub fn quit(player: &Player) {
    let mut file = OpenOptions::new()
    .append(true)
    .create(true)
    .open(path::Path::new(".Space_Life_data")
        .join("scores.txt")
        .to_str()
        .unwrap()
    ).unwrap();
    file.write_all(
        format!(
            "---- \nDate: {}\nProgress:\n   Level: {}\n   XP: {}\n----\n",
            chrono::Local::now().format("%d/%m/%Y %H:%M").to_string(),
            player.level,
            player.xp
        ).as_bytes()
    ).unwrap();
    macroquad::miniquad::window::order_quit();
}
