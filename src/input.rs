use macroquad::prelude::*;

#[derive(Default)]
pub struct Input {
    pub dir: f32,
    pub jump: bool,
    pub attack: bool,
    was_jump: bool,
    was_attack: bool,
}

/// Dokunulan noktalar (parmaklar + basılı sol fare)
fn pointers() -> Vec<Vec2> {
    let mut p: Vec<Vec2> = touches()
        .iter()
        .filter(|t| !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled))
        .map(|t| t.position)
        .collect();
    if is_mouse_button_down(MouseButton::Left) {
        p.push(mouse_position().into());
    }
    p
}

/// Sol, sağ, zıpla, saldır butonları
fn buttons() -> [(Vec2, &'static str); 4] {
    let (w, h) = (screen_width(), screen_height());
    let s = h / 720.0;
    [
        (vec2(100.0 * s, h - 100.0 * s), "<"),
        (vec2(250.0 * s, h - 100.0 * s), ">"),
        (vec2(w - 250.0 * s, h - 100.0 * s), "ZIPLA"),
        (vec2(w - 100.0 * s, h - 150.0 * s), "VUR"),
    ]
}

impl Input {
    pub fn update(&mut self) {
        let r = 65.0 * screen_height() / 720.0;
        let points = pointers();
        let held = buttons().map(|(c, _)| points.iter().any(|p| p.distance(c) < r));
        let free_click = is_mouse_button_down(MouseButton::Left) && !held.contains(&true);

        let left = held[0] || free_click || is_key_down(KeyCode::A) || is_key_down(KeyCode::Left);
        let right = held[1]
            || is_mouse_button_down(MouseButton::Right)
            || is_key_down(KeyCode::D)
            || is_key_down(KeyCode::Right);
        self.dir = (right as i32 - left as i32) as f32;

        let jump = held[2] || is_key_down(KeyCode::M) || is_key_down(KeyCode::Space);
        let attack = held[3] || is_key_down(KeyCode::R);
        self.jump = jump && !self.was_jump;
        self.attack = attack && !self.was_attack;
        self.was_jump = jump;
        self.was_attack = attack;
    }

    pub fn draw(&self) {
        let s = screen_height() / 720.0;
        for (c, label) in buttons() {
            draw_circle(c.x, c.y, 60.0 * s, Color::new(0.0, 0.0, 0.0, 0.35));
            let size = measure_text(label, None, (28.0 * s) as u16, 1.0);
            draw_text(label, c.x - size.width / 2.0, c.y + 9.0 * s, 28.0 * s, WHITE);
        }
    }
}
