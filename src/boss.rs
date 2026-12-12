use macroquad::prelude::*;

use crate::player::Player;

pub struct Boss {
    pub name: &'static str,
    pub hp: i32,
    pub max_hp: i32,
    x: f32,
    y: f32,
    vy: f32,
    timer: f32,
    flash: f32,
    color: Color,
    shots: Vec<(Vec2, Vec2)>,
}

const SIZE: f32 = 100.0;
const GROUND: f32 = 520.0 - SIZE;

impl Boss {
    pub fn new(level: usize) -> Self {
        let (name, hp, color) = if level == 0 {
            ("TAS DEVI", 120, Color::new(0.35, 0.38, 0.45, 1.0))
        } else {
            ("ALEV LORDU", 200, Color::new(0.6, 0.12, 0.08, 1.0))
        };
        Self { name, hp, max_hp: hp, x: 1100.0, y: GROUND, vy: 0.0, timer: 2.0, flash: 0.0, color, shots: Vec::new() }
    }

    pub fn update(&mut self, dt: f32, player: &mut Player, damage: i32) {
        // Canı yarıya inince öfkelenir
        let rage = if self.hp * 2 < self.max_hp { 1.5 } else { 1.0 };
        let dir = (player.x - self.x - SIZE / 2.0).signum();
        self.x = (self.x + dir * 75.0 * rage * dt).clamp(0.0, 2000.0);
        self.vy += 900.0 * dt;
        self.y = (self.y + self.vy * dt).min(GROUND);
        self.flash = (self.flash - dt).max(0.0);
        self.timer -= dt * rage;

        if self.timer <= 0.0 {
            self.timer = 2.2;
            if rand::gen_range(0, 2) == 0 && self.y >= GROUND {
                self.vy = -520.0;
            } else {
                let from = vec2(self.x + SIZE / 2.0, self.y + 40.0);
                let aim = (player.rect().center() - from).normalize_or_zero();
                self.shots.push((from, aim * 280.0 * rage));
            }
        }

        for (pos, vel) in &mut self.shots {
            *pos += *vel * dt;
            if player.rect().contains(*pos) {
                player.hurt();
            }
        }
        self.shots.retain(|(p, _)| p.y < 520.0 && p.x > -200.0 && p.x < 2400.0);

        let body = Rect::new(self.x, self.y, SIZE, SIZE);
        if player.sword().is_some_and(|s| s.overlaps(&body)) && self.flash <= 0.0 {
            self.hp -= damage;
            self.flash = 0.4;
        } else if self.flash <= 0.0 && body.overlaps(&player.rect()) {
            player.hurt();
        }
    }

    pub fn draw(&self) {
        let c = if self.flash > 0.25 { WHITE } else { self.color };
        let (x, y) = (self.x, self.y);
        draw_triangle(vec2(x, y + 10.0), vec2(x + 5.0, y - 35.0), vec2(x + 30.0, y), DARKGRAY);
        draw_triangle(vec2(x + 70.0, y), vec2(x + 95.0, y - 35.0), vec2(x + SIZE, y + 10.0), DARKGRAY);
        draw_rectangle(x, y, SIZE, SIZE, c);
        draw_rectangle_lines(x, y, SIZE, SIZE, 8.0, BLACK);
        draw_circle(x + 30.0, y + 35.0, 10.0, YELLOW);
        draw_circle(x + 70.0, y + 35.0, 10.0, YELLOW);
        draw_rectangle(x + 25.0, y + 65.0, 50.0, 12.0, BLACK);
        for (p, _) in &self.shots {
            draw_circle(p.x, p.y, 18.0, Color::new(1.0, 0.5, 0.0, 0.4));
            draw_circle(p.x, p.y, 10.0, YELLOW);
        }
    }
}
