//! 图形验证码实现：PNG 绘制（`image`/`imageproc`）+ 进程内 TTL 缓存（`moka`）。
//!
//! - 字符集与归一化规则由 [`crate::domain::captcha`] 提供，本层只负责绘制、编码与缓存。
//! - PNG 绘制为 CPU 密集操作，一律经 `spawn_blocking` 执行，避免阻塞 async worker。
//! - 字体经 `include_bytes!` 嵌入二进制，镜像/运行时不依赖外部字体文件。
//! - **本结构不实现 `Debug`**：其内部缓存持有答案明文，禁止被意外打印。

use std::time::Duration;

use ab_glyph::{FontArc, PxScale};
use base64::Engine as _;
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use imageproc::drawing::{draw_line_segment_mut, draw_text_mut};
use moka::future::Cache;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use uuid::Uuid;

use crate::domain::captcha;
use crate::domain::ports::{Captcha, CaptchaIssuer, PortError};

/// 内嵌粗体字体（构建期写入二进制，运行时不依赖外部文件）。
const FONT_BYTES: &[u8] = include_bytes!("../../../assets/fonts/arialbd.ttf");

const IMAGE_WIDTH: u32 = 130;
const IMAGE_HEIGHT: u32 = 48;
/// 浅色背景。
const BACKGROUND: [u8; 4] = [248, 248, 248, 255];
/// 字符与干扰使用的固定深色系（避免彩虹色）。
const DARK_COLORS: [[u8; 4]; 5] = [
    [32, 32, 96, 255],
    [96, 24, 24, 255],
    [24, 72, 48, 255],
    [72, 32, 96, 255],
    [24, 48, 96, 255],
];
const MIN_LINES: usize = 2;
const MAX_LINES: usize = 3;
const MIN_NOISE: usize = 20;
const MAX_NOISE: usize = 30;
/// 单字符基准字号。
const FONT_SIZE: f32 = 26.0;

/// 基于 PNG 绘制与 moka 缓存的验证码签发/校验实现。
pub struct PngCaptchaIssuer {
    cache: Cache<String, String>,
    length: usize,
    /// 确定性答案种子（仅测试注入；`None` 时使用线程随机源）。
    answer_seed: Option<u64>,
}

impl PngCaptchaIssuer {
    /// 生产构造：答案使用线程随机源。
    pub fn new(ttl_seconds: u64, capacity: u64, length: usize) -> Self {
        Self::build(ttl_seconds, capacity, length, None)
    }

    /// 测试构造：固定种子使答案可复现（同一 seed 生成同一答案），用于一次性语义的确定性验证。
    pub fn with_seed(ttl_seconds: u64, capacity: u64, length: usize, seed: u64) -> Self {
        Self::build(ttl_seconds, capacity, length, Some(seed))
    }

    fn build(ttl_seconds: u64, capacity: u64, length: usize, answer_seed: Option<u64>) -> Self {
        let cache = Cache::builder()
            .time_to_live(Duration::from_secs(ttl_seconds))
            .max_capacity(capacity)
            .build();
        Self {
            cache,
            length,
            answer_seed,
        }
    }

    fn generate_answer(&self) -> String {
        match self.answer_seed {
            Some(seed) => {
                let mut rng = StdRng::seed_from_u64(seed);
                captcha::generate_answer(self.length, &mut rng)
            }
            None => {
                let mut rng = rand::rng();
                captcha::generate_answer(self.length, &mut rng)
            }
        }
    }
}

#[async_trait::async_trait]
impl CaptchaIssuer for PngCaptchaIssuer {
    async fn issue(&self) -> Result<Captcha, PortError> {
        let answer = self.generate_answer();
        let normalized = captcha::normalize_code(&answer);
        let code_key = Uuid::new_v4().to_string();
        let font = load_font()?;

        // PNG 绘制是 CPU 密集操作：放入阻塞线程池，避免占用 async worker。
        let captcha_picture =
            tokio::task::spawn_blocking(move || render_png_data_uri(&answer, &font))
                .await
                .map_err(|err| {
                    PortError::Failure(format!("captcha render task failed: {err}"))
                })??;

        self.cache.insert(code_key.clone(), normalized).await;
        Ok(Captcha {
            code_key,
            captcha_picture,
        })
    }

    async fn verify(&self, code_key: &str, answer: &str) -> Result<bool, PortError> {
        // 一次性语义：先取值，随即移除；无论命中与否都消费该 key。
        let stored = self.cache.get(code_key).await;
        self.cache.remove(code_key).await;
        let normalized = captcha::normalize_code(answer);
        Ok(matches!(stored, Some(value) if value == normalized))
    }
}

fn load_font() -> Result<FontArc, PortError> {
    FontArc::try_from_slice(FONT_BYTES)
        .map_err(|err| PortError::Failure(format!("embedded font is invalid: {err}")))
}

/// 绘制 PNG 并编码为 `data:image/png;base64,...`。
fn render_png_data_uri(answer: &str, font: &FontArc) -> Result<String, PortError> {
    let image = render_image(answer, font);
    let mut bytes = Vec::new();
    DynamicImage::ImageRgba8(image)
        .write_to(&mut std::io::Cursor::new(&mut bytes), ImageFormat::Png)
        .map_err(|err| PortError::Failure(format!("captcha encode failed: {err}")))?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
    Ok(format!("data:image/png;base64,{encoded}"))
}

fn render_image(answer: &str, font: &FontArc) -> RgbaImage {
    let mut rng = rand::rng();
    let mut image = RgbaImage::from_pixel(IMAGE_WIDTH, IMAGE_HEIGHT, Rgba(BACKGROUND));

    // 2-3 条干扰线。
    let line_count = rng.random_range(MIN_LINES..=MAX_LINES);
    for _ in 0..line_count {
        let color = Rgba(pick_dark(&mut rng));
        let start = (
            rng.random_range(0..IMAGE_WIDTH) as f32,
            rng.random_range(0..IMAGE_HEIGHT) as f32,
        );
        let end = (
            rng.random_range(0..IMAGE_WIDTH) as f32,
            rng.random_range(0..IMAGE_HEIGHT) as f32,
        );
        draw_line_segment_mut(&mut image, start, end, color);
    }

    // 20-30 个噪点。
    let noise_count = rng.random_range(MIN_NOISE..=MAX_NOISE);
    for _ in 0..noise_count {
        let color = Rgba(pick_dark(&mut rng));
        let x = rng.random_range(0..IMAGE_WIDTH);
        let y = rng.random_range(0..IMAGE_HEIGHT);
        image.put_pixel(x, y, color);
    }

    // 逐字符绘制：随机 x 间距、y 偏移 ±3、随机深色、轻微字号抖动。
    let characters: Vec<char> = answer.chars().collect();
    let slots = characters.len().max(1) as u32;
    let step = IMAGE_WIDTH / (slots + 1);
    let mut cursor_x = step as i32;
    for character in characters {
        let color = Rgba(pick_dark(&mut rng));
        let scale = PxScale::from(FONT_SIZE + rng.random_range(-2.0..2.0));
        let x = cursor_x + rng.random_range(-3..=3);
        let y = 8 + rng.random_range(-3..=3);
        draw_text_mut(&mut image, color, x, y, scale, font, &character.to_string());
        cursor_x += step as i32;
    }

    image
}

fn pick_dark(rng: &mut impl Rng) -> [u8; 4] {
    DARK_COLORS[rng.random_range(0..DARK_COLORS.len())]
}
