mod animation;
mod boss;
mod camera;
mod input;
mod player;
mod world;

use macroquad::audio::{load_sound, play_sound, stop_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;

use animation::Animator;
use boss::Boss;
use camera::CameraFollow;
use input::Input;
use player::{Player, HEROES};
use world::World;

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Menu,
    Heroes,
    Play,
    End(bool),
}

fn text_center(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let m = measure_text(text, None, size as u16, 1.0);
    draw_text(text, x - m.width / 2.0, y, size, color);
}

/// Ortalanmış buton; tıklanınca veya dokunulunca true döner
fn button(text: &str, x: f32, y: f32, s: f32, tap: Option<Vec2>) -> bool {
    let r = Rect::new(x - 150.0 * s, y - 35.0 * s, 300.0 * s, 70.0 * s);
    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.05, 0.08, 0.15, 0.8));
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 4.0 * s, GOLD);
    text_center(text, x, y + 12.0 * s, 36.0 * s, WHITE);
    tap.is_some_and(|p| r.contains(p))
}

fn start_music(music: &Option<Sound>, on: bool) {
    if let (Some(sound), true) = (music, on) {
        play_sound(sound, PlaySoundParams { looped: true, volume: 0.5 });
    }
}

#[macroquad::main("SkyGame 2D")]
async fn main() {
    simulate_mouse_with_touch(false);

    let knight = load_texture("assets/knight_sheet.png")
        .await
        .expect("assets/knight_sheet.png yuklenemedi");
    knight.set_filter(FilterMode::Nearest);

    // İsteğe bağlı: dosya yoksa oyun sessiz çalışır
    let music = load_sound("assets/music.ogg").await.ok();
    let world = World::new().await;

    let mut screen = Screen::Menu;
    let mut hero = 0;
    let mut level = 0;
    let mut music_on = true;
    let mut player = Player::new(HEROES[hero].hp);
    let mut animator = Animator::new(&knight);
    let mut camera = CameraFollow::new(&player);
    let mut boss = Boss::new(level);
    let mut input = Input::default();

    start_music(&music, music_on);

    loop {
        let dt = get_frame_time().min(1.0 / 30.0);
        let (w, h) = (screen_width(), screen_height());
        let s = h / 720.0;
        let tap = touches()
            .iter()
            .find(|t| t.phase == TouchPhase::Started)
            .map(|t| t.position)
            .or_else(|| is_mouse_button_pressed(MouseButton::Left).then(|| mouse_position().into()));

        clear_background(SKYBLUE);
        set_default_camera();
        let scroll = if screen == Screen::Play { camera.x() } else { get_time() as f32 * 120.0 };
        world.draw_background(scroll);

        match screen {
            Screen::Menu => {
                text_center("SKYGAME 2D", w / 2.0, 170.0 * s, 110.0 * s, DARKBLUE);
                if button("OYUNA BASLA", w / 2.0, 310.0 * s, s, tap) {
                    level = 0;
                    player = Player::new(HEROES[hero].hp);
                    camera = CameraFollow::new(&player);
                    boss = Boss::new(level);
                    input = Input::default();
                    screen = Screen::Play;
                } else if button("KARAKTERLER", w / 2.0, 400.0 * s, s, tap) {
                    screen = Screen::Heroes;
                } else if button(if music_on { "MUZIK: ACIK" } else { "MUZIK: KAPALI" }, w / 2.0, 490.0 * s, s, tap) {
                    music_on = !music_on;
                    if let Some(sound) = &music {
                        stop_sound(sound);
                    }
                    start_music(&music, music_on);
                }
            }
            Screen::Heroes => {
                for (i, h_) in HEROES.iter().enumerate() {
                    let x = w / 2.0 + (i as f32 - 1.0) * 330.0 * s;
                    // Sprite sayfasının ilk karesi
                    draw_texture_ex(&knight, x - 125.0 * s, 150.0 * s, h_.tint, DrawTextureParams {
                        dest_size: Some(vec2(250.0 * s, 200.0 * s)),
                        source: Some(Rect::new(0.0, 0.0, knight.width() / 6.0, knight.height() / 5.0)),
                        ..Default::default()
                    });
                    let info = format!("Can {}  Guc {}  Hiz {:.0}", h_.hp, h_.damage, h_.speed);
                    text_center(&info, x, 390.0 * s, 24.0 * s, BLACK);
                    if button(h_.name, x, 450.0 * s, s, tap) {
                        hero = i;
                        screen = Screen::Menu;
                    }
                }
            }
            Screen::Play => {
                input.update();
                player.update(dt, &input, HEROES[hero].speed, &world.platforms);
                boss.update(dt, &mut player, HEROES[hero].damage);
                animator.update(dt, &player);
                camera.update(dt, &player);

                camera.apply();
                world.draw();
                boss.draw();
                // Hasar alınca karakter yanıp söner
                if player.invincible <= 0.0 || (player.invincible * 10.0) as i32 % 2 == 0 {
                    animator.draw(&knight, &player, HEROES[hero].tint);
                }

                set_default_camera();
                for i in 0..player.hp {
                    draw_circle((40.0 + i as f32 * 40.0) * s, 40.0 * s, 15.0 * s, RED);
                }
                let ratio = (boss.hp.max(0) as f32) / boss.max_hp as f32;
                text_center(boss.name, w / 2.0, 35.0 * s, 32.0 * s, BLACK);
                draw_rectangle(w / 2.0 - 200.0 * s, 50.0 * s, 400.0 * s, 18.0 * s, DARKGRAY);
                draw_rectangle(w / 2.0 - 200.0 * s, 50.0 * s, 400.0 * s * ratio, 18.0 * s, RED);
                input.draw();

                if player.hp <= 0 {
                    screen = Screen::End(false);
                } else if boss.hp <= 0 {
                    if level == 0 {
                        level = 1;
                        boss = Boss::new(level);
                        player = Player::new(HEROES[hero].hp);
                        camera = CameraFollow::new(&player);
                    } else {
                        screen = Screen::End(true);
                    }
                }
                if is_key_pressed(KeyCode::Escape) {
                    screen = Screen::Menu;
                }
            }
            Screen::End(won) => {
                text_center(if won { "KAZANDIN!" } else { "KAYBETTIN" }, w / 2.0, 250.0 * s, 100.0 * s, if won { GOLD } else { RED });
                if button("ANA MENU", w / 2.0, 420.0 * s, s, tap) {
                    screen = Screen::Menu;
                }
            }
        }

        next_frame().await;
    }
}
