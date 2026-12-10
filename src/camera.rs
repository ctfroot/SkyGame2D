use macroquad::prelude::*;

use crate::player::Player;

pub struct CameraFollow {
    x: f32,
}

impl CameraFollow {
    pub fn new(player: &Player) -> Self {
        Self { x: player.x }
    }

    pub fn update(&mut self, delta: f32, player: &Player) {
        let target = player.x + player.size / 2.0;
        self.x += (target - self.x) * (1.0 - (-5.0 * delta).exp());
    }

    pub fn x(&self) -> f32 {
        self.x
    }

    pub fn apply(&self) {
        // Her ekran boyutunda aynı yükseklikte dünya görünür
        let scale = screen_height() / 600.0;
        set_camera(&Camera2D {
            target: vec2(self.x, 350.0),
            zoom: vec2(2.0 * scale / screen_width(), 2.0 * scale / screen_height()),
            ..Default::default()
        });
    }
}
