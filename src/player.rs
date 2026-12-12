use macroquad::prelude::*;

use crate::input::Input;

pub struct Hero {
    pub name: &'static str,
    pub tint: Color,
    pub hp: i32,
    pub speed: f32,
    pub damage: i32,
}

pub const HEROES: [Hero; 3] = [
    Hero { name: "SOVALYE", tint: WHITE, hp: 5, speed: 260.0, damage: 10 },
    Hero { name: "ATES", tint: Color::new(1.0, 0.55, 0.45, 1.0), hp: 4, speed: 270.0, damage: 15 },
    Hero { name: "GOLGE", tint: Color::new(0.6, 0.55, 1.0, 1.0), hp: 3, speed: 350.0, damage: 12 },
];

pub struct Player {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub velocity_y: f32,
    pub on_ground: bool,
    pub facing: f32,
    pub running_mode: bool,
    pub moving: bool,
    pub attack_timer: f32,
    pub hp: i32,
    pub invincible: f32,
}

impl Player {
    pub fn new(hp: i32) -> Self {
        Self {
            x: 200.0,
            y: 400.0,
            size: 40.0,
            velocity_y: 0.0,
            on_ground: false,
            facing: 1.0,
            running_mode: true,
            moving: false,
            attack_timer: 0.0,
            hp,
            invincible: 0.0,
        }
    }

    pub fn update(&mut self, dt: f32, input: &Input, speed: f32, platforms: &[Rect]) {
        // Dünyadan düşerse platformun üstüne geri döner
        if self.y > 900.0 {
            self.y = 300.0;
            self.velocity_y = 0.0;
        }
        self.moving = input.dir != 0.0;
        if self.moving {
            self.facing = input.dir;
        }
        self.x = (self.x + input.dir * speed * dt).clamp(0.0, 2100.0);

        self.attack_timer = (self.attack_timer - dt).max(0.0);
        self.invincible = (self.invincible - dt).max(0.0);
        if input.attack && self.attack_timer <= 0.0 {
            self.attack_timer = 0.45;
        }
        if input.jump && self.on_ground {
            self.velocity_y = -480.0;
        }

        let previous_bottom = self.y + self.size;
        self.velocity_y += 900.0 * dt;
        self.y += self.velocity_y * dt;
        self.on_ground = false;

        if self.velocity_y >= 0.0 {
            for p in platforms {
                let overlap = self.x + self.size > p.x && self.x < p.x + p.w;
                if overlap && previous_bottom <= p.y && self.y + self.size >= p.y {
                    self.y = p.y - self.size;
                    self.velocity_y = 0.0;
                    self.on_ground = true;
                }
            }
        }
    }

    pub fn rect(&self) -> Rect {
        Rect::new(self.x, self.y, self.size, self.size)
    }

    /// Kılıcın vurduğu alan (yalnızca saldırı sırasında)
    pub fn sword(&self) -> Option<Rect> {
        let x = if self.facing > 0.0 { self.x + self.size } else { self.x - 60.0 };
        (self.attack_timer > 0.2).then(|| Rect::new(x, self.y - 20.0, 60.0, 60.0))
    }

    pub fn hurt(&mut self) {
        if self.invincible <= 0.0 {
            self.hp -= 1;
            self.invincible = 1.2;
        }
    }
}
