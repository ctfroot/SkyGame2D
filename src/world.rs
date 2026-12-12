use macroquad::prelude::*;

// Arka plan görseli programın içine gömülüdür: dosya yolu/paketleme sorunu çıkmaz.
const BACKGROUND: &[u8] = include_bytes!("../assets/background.png");
// 0.0 = sabit arka plan, 1.0 = dünya ile aynı hızda
const PARALLAX: f32 = 0.15;

pub struct World {
    pub platforms: Vec<Rect>,
    background: Texture2D,
}

impl World {
    pub fn new() -> Self {
        let background = Texture2D::from_file_with_format(BACKGROUND, None);
        background.set_filter(FilterMode::Linear);

        Self {
            platforms: vec![
                Rect::new(-1000.0, 520.0, 10000.0, 500.0),
                Rect::new(350.0, 450.0, 130.0, 25.0),
                Rect::new(570.0, 390.0, 130.0, 25.0),
                Rect::new(820.0, 330.0, 150.0, 25.0),
                Rect::new(1100.0, 440.0, 180.0, 25.0),
                Rect::new(1450.0, 380.0, 150.0, 25.0),
                Rect::new(1750.0, 320.0, 150.0, 25.0),
            ],
            background,
        }
    }

    /// Ekran koordinatlarında çizilir: set_default_camera() sonrasında çağırın.
    pub fn draw_background(&self, camera_x: f32) {
        let (sw, sh) = (screen_width(), screen_height());
        let tex = &self.background;
        let scale = (sw / tex.width()).max(sh / tex.height());
        let size = vec2(tex.width() * scale, tex.height() * scale);

        // Görsel yatayda kusursuz tekrar eder; en fazla 2 çizim yapılır
        let mut x = -(camera_x * PARALLAX).rem_euclid(size.x);
        let y = sh - size.y;

        while x < sw {
            draw_texture_ex(
                tex,
                x.floor(),
                y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(size.x + 1.0, size.y)),
                    ..Default::default()
                },
            );
            x += size.x;
        }
    }

    /// Oyun kamerası aktifken çağırın.
    pub fn draw(&self) {
        for p in &self.platforms {
            draw_rectangle(p.x, p.y, p.w, p.h, BROWN);
            draw_rectangle(p.x, p.y, p.w, 8.0, GREEN);
        }
    }
}
