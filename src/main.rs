mod animation;
mod audio;
mod boss;
mod camera;
mod input;
mod player;
mod world;

use macroquad::prelude::*;

use animation::Animator;
use audio::Music;
use boss::Boss;
use camera::CameraFollow;
use input::{ui_scale, Input};
use player::{Player, HEROES};
use world::World;

// Görseller programın içine gömülüdür: eksik dosya yüzünden çökme olmaz.
const KNIGHT: &[u8] = include_bytes!("../assets/knight_sheet.png");

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Menu,
    Heroes,
    Play,
    End(bool),
}

struct Run {
    player: Player,
    camera: CameraFollow,
    boss: Boss,
    level: usize,
}

impl Run {
    fn new(hero: usize, level: usize) -> Self {
        let player = Player::new(HEROES[hero].hp);
        let camera = CameraFollow::new(&player);
        Self { player, camera, boss: Boss::new(level), level }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "SkyGame 2D".to_owned(),
        window_width: 1280,
        window_height: 720,
        ..Default::default()
    }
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

#[macroquad::main(window_conf)]
async fn main() {
    rand::srand((get_time() * 1000.0) as u64);
    simulate_mouse_with_touch(false);

    let knight = Texture2D::from_file_with_format(KNIGHT, None);
    knight.set_filter(FilterMode::Nearest);

    let world = World::new();
    let music = Music::load().await;
    let mut animator = Animator::new(&knight);

    let mut screen = Screen::Menu;
    let mut hero = 0;
    let mut music_on = true;
    let mut run = Run::new(hero, 0);
    let mut input = Input::default();

    music.set(music_on);

    loop {
        // Uygulama arka plandan dönünce büyük zaman sıçraması olmasın
        let dt = get_frame_time().clamp(0.0, 1.0 / 30.0);
        let (w, h) = (screen_width(), screen_height());
        let s = ui_scale();

        let tap: Option<Vec2> = touches()
            .iter()
            .find(|t| matches!(t.phase, TouchPhase::Started))
            .map(|t| t.position)
            .or_else(|| {
                is_mouse_button_pressed(MouseButton::Left).then(|| Vec2::from(mouse_position()))
            });

        clear_background(SKYBLUE);
        set_default_camera();
        let scroll = if screen == Screen::Play { run.camera.x() } else { get_time() as f32 * 120.0 };
        world.draw_background(scroll);

        match screen {
            Screen::Menu => {
                text_center("SKYGAME 2D", w / 2.0, h * 0.25, 110.0 * s, DARKBLUE);
                if button("OYUNA BASLA", w / 2.0, h * 0.45, s, tap) {
                    run = Run::new(hero, 0);
                    input = Input::default();
                    screen = Screen::Play;
                } else if button("KARAKTERLER", w / 2.0, h * 0.45 + 90.0 * s, s, tap) {
                    screen = Screen::Heroes;
                } else if button(
                    if music_on { "MUZIK: ACIK" } else { "MUZIK: KAPALI" },
                    w / 2.0,
                    h * 0.45 + 180.0 * s,
                    s,
                    tap,
                ) {
                    music_on = !music_on;
                    music.set(music_on);
                }
            }
            Screen::Heroes => {
                for (i, hh) in HEROES.iter().enumerate() {
                    let x = w / 2.0 + (i as f32 - 1.0) * 330.0 * s;
                    draw_texture_ex(
                        &knight,
                        x - 125.0 * s,
                        h * 0.2,
                        hh.tint,
                        DrawTextureParams {
                            dest_size: Some(vec2(250.0 * s, 200.0 * s)),
                            source: Some(Rect::new(0.0, 0.0, knight.width() / 6.0, knight.height() / 5.0)),
                            ..Default::default()
                        },
                    );
                    let info = format!("Can {}  Guc {}  Hiz {:.0}", hh.hp, hh.damage, hh.speed);
                    text_center(&info, x, h * 0.2 + 250.0 * s, 24.0 * s, BLACK);
                    if button(hh.name, x, h * 0.2 + 310.0 * s, s, tap) {
                        hero = i;
                        screen = Screen::Menu;
                    }
                }
            }
            Screen::Play => {
                input.update();
                run.player.update(dt, &input, HEROES[hero].speed, &world.platforms);
                run.boss.update(dt, &mut run.player, HEROES[hero].damage);
                animator.update(dt, &run.player);
                run.camera.update(dt, &run.player);

                run.camera.apply();
                world.draw();
                run.boss.draw();
                // Hasar alınca karakter yanıp söner
                if run.player.invincible <= 0.0 || (run.player.invincible * 10.0) as i32 % 2 == 0 {
                    animator.draw(&knight, &run.player, HEROES[hero].tint);
                }

                set_default_camera();
                for i in 0..run.player.hp.max(0) {
                    draw_circle((40.0 + i as f32 * 40.0) * s, 40.0 * s, 15.0 * s, RED);
                }
                let ratio = (run.boss.hp.max(0) as f32) / run.boss.max_hp as f32;
                text_center(run.boss.name, w / 2.0, 35.0 * s, 32.0 * s, BLACK);
                draw_rectangle(w / 2.0 - 200.0 * s, 50.0 * s, 400.0 * s, 18.0 * s, DARKGRAY);
                draw_rectangle(w / 2.0 - 200.0 * s, 50.0 * s, 400.0 * s * ratio, 18.0 * s, RED);
                input.draw();

                // Sağ üstte menüye dönüş butonu
                let pause = vec2(w - 50.0 * s, 50.0 * s);
                draw_circle(pause.x, pause.y, 32.0 * s, Color::new(0.0, 0.0, 0.0, 0.35));
                text_center("II", pause.x, pause.y + 10.0 * s, 30.0 * s, WHITE);

                if run.player.hp <= 0 {
                    screen = Screen::End(false);
                } else if run.boss.hp <= 0 {
                    if run.level == 0 {
                        run = Run::new(hero, 1);
                    } else {
                        screen = Screen::End(true);
                    }
                } else if is_key_pressed(KeyCode::Escape) || tap.is_some_and(|p| p.distance(pause) < 45.0 * s) {
                    screen = Screen::Menu;
                }
            }
            Screen::End(won) => {
                let (text, color) = if won { ("KAZANDIN!", GOLD) } else { ("KAYBETTIN", RED) };
                text_center(text, w / 2.0, h * 0.35, 100.0 * s, color);
                if button("ANA MENU", w / 2.0, h * 0.6, s, tap) {
                    screen = Screen::Menu;
                }
            }
        }

        next_frame().await;
    }
}
