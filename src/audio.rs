// Müzik isteğe bağlıdır: yalnızca `--features music` ile derlenirse çalışır.
// Böylece ses kütüphanesi kaynaklı derleme/çökme sorunları varsayılan sürümü etkilemez.

#[cfg(feature = "music")]
mod imp {
    use macroquad::audio::{load_sound, play_sound, stop_sound, PlaySoundParams, Sound};

    pub struct Music(Option<Sound>);

    impl Music {
        pub async fn load() -> Self {
            for path in ["assets/music.ogg", "music.ogg"] {
                if let Ok(sound) = load_sound(path).await {
                    return Self(Some(sound));
                }
            }
            Self(None)
        }

        pub fn set(&self, on: bool) {
            if let Some(sound) = &self.0 {
                stop_sound(sound);
                if on {
                    play_sound(sound, PlaySoundParams { looped: true, volume: 0.5 });
                }
            }
        }
    }
}

#[cfg(not(feature = "music"))]
mod imp {
    pub struct Music;

    impl Music {
        pub async fn load() -> Self {
            Self
        }

        pub fn set(&self, _on: bool) {}
    }
}

pub use imp::Music;
