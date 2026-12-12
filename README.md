

"📥 Android APK İndir" (https://github.com/ctfroot/SkyGame2D/releases/latest)"

# SkyGame2D

Rust ve [Macroquad](https://macroquad.rs) ile yazılmış, boss savaşlarına dayalı küçük bir 2D platform oyunu.

> **Not:** Bu proje bir hobi olarak yapıldı ve **şu an geliştirilmiyor.**

## Oyun nasıl bir şey?

Bir kahraman seçiyorsun, platformların üzerinde zıplayıp kaçıyorsun ve kılıcınla bossları yenmeye çalışıyorsun. İki bossu da yenersen oyunu kazanıyorsun, canın biterse kaybediyorsun.

Arka planda gün doğumu, bulutlar, ışık huzmeleri ve sisli dağlar var; kamera hareket ettikçe arka plan da hafifçe kayıyor.

## Özellikler

- Ana menü, karakter seçimi ve müzik aç/kapat
- Farklı can, güç ve hıza sahip 3 karakter
- Arka arkaya 2 boss savaşı
- Klavye, fare ve ekran butonlarıyla kontrol

## Karakterler

| Karakter | Can | Güç | Hız |
|---|---|---|---|
| Şövalye | 5 | 10 | 260 |
| Ateş | 4 | 15 | 270 |
| Gölge | 3 | 12 | 350 |

## Bosslar

1. **Taş Devi**
2. **Alev Lordu** (daha dayanıklı)

Bosslar seni takip eder, zıplar ve ateş topu atar. Canları yarının altına inince öfkelenip hızlanırlar.

## Kontroller

| İşlem | Tuş |
|---|---|
| Sola git | `A`, `←` veya sol fare tuşu |
| Sağa git | `D`, `→` veya sağ fare tuşu |
| Zıpla | `Boşluk` veya `M` |
| Vur | `R` |
| Ana menüye dön | `Esc` |

Ekrandaki butonları da kullanabilirsin.

## Linux'ta çalıştırma

Aşağıdaki komutlar Ubuntu / Debian tabanlı sistemler içindir.

### 1. Gerekli paketleri kur

```bash
sudo apt update
sudo apt install -y git curl build-essential pkg-config \
    libx11-dev libxi-dev libgl1-mesa-dev
```

### 2. Rust'ı kur

Rust zaten kuruluysa bu adımı atla.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

### 3. Oyunu indir ve çalıştır

```bash
git clone https://github.com/ctfroot/SkyGame2D
cd SkyGame2D
cargo run --release
```

İlk derleme birkaç dakika sürebilir.

> Komutu `Cargo.toml` dosyasının bulunduğu klasörde çalıştır. Aksi halde oyun `assets` klasörünü bulamaz.

## Müzik ekleme (isteğe bağlı)

Müzik varsayılan olarak kapalı derlenir. Açmak için `assets/music.ogg` dosyasını koy, ses kütüphanesini kur ve özellikle çalıştır:

```bash
sudo apt install -y libasound2-dev
cargo run --release --features music
```

Dosya yoksa oyun sessiz çalışır.

## Proje yapısı

```
SkyGame2D/
├── Cargo.toml
├── assets/
│   ├── background.png
│   ├── knight_sheet.png
│   └── music.ogg        (isteğe bağlı)
└── src/
    ├── main.rs          Menü ve oyun döngüsü
    ├── player.rs        Karakterler ve fizik
    ├── boss.rs          Boss davranışları
    ├── input.rs         Kontroller (klavye, fare, dokunmatik)
    ├── audio.rs         İsteğe bağlı müzik
    ├── camera.rs        Kamera takibi
    ├── animation.rs     Karakter animasyonu
    └── world.rs         Platformlar ve arka plan
```
