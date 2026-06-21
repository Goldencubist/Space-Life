// STRUCTS
use macroquad::input::{is_key_down, KeyCode};

pub struct Player {
    pub draw_pos: (f32, f32),
    pub pos: (f32, f32),
    pub speed: f32,
    pub size: f32,
    pub xp: u8,
    pub level: u8,
    pub mining: bool,
    pub mining_spd: u16,
    pub rotation: f32
}

impl Player {
    pub fn update(&mut self) {
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) { self.pos.1 -= self.speed }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) { self.pos.0 -= self.speed }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) { self.pos.1 += self.speed }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) { self.pos.0 += self.speed }
        if self.xp >= 50 + (self.level - 1) * 10 && self.level < 255 {
            self.speed += 0.5;
            self.mining_spd += 1;
            self.level += 1;
            if self.size < 20.0 + std::f32::EPSILON { self.size += 0.5 }
            self.xp = 0
        }
    }
    pub fn mine(&mut self, asteroid: &mut Asteroid) {
        asteroid.ores = asteroid.ores.saturating_sub(self.mining_spd);
        asteroid.size -= self.mining_spd as f32;
        self.xp += 1
    }
}

pub struct Asteroid {
    pub draw_pos: (f32, f32),
    pub pos: (f32, f32),
    pub size: f32,
    pub color: macroquad::color::Color,
    pub ores: u16
}

impl Asteroid {
    pub fn update_draw_pos(&mut self, player: &Player) {
            self.draw_pos.0 = self.pos.0 - player.pos.0 + player.draw_pos.0;
            self.draw_pos.1 = self.pos.1 - player.pos.1 + player.draw_pos.1;
    }
}
