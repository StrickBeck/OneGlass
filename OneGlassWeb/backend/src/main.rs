//! HTTP-сервер OneGlass: тот же анализ пробы, что в настольной программе.
//!
//! Распознавание и текстовое описание не копируются, а подключаются
//! прямо из исходников программы (`src/` в корне репозитория Aisana), поэтому сайт и программа
//! всегда считают одинаково.
//!
//! API (все ответы — JSON, ошибки — `{"error": "..."}`):
//! - `GET  /api/health`  — сервер жив;
//! - `POST /api/preview` — multipart-поле `file` → JPEG-превью снимка (браузер не умеет TIFF);
//! - `POST /api/analyze` — multipart-поля `uv`, `green`, `red` → все детекции с оценкой ≥ 5 %;
//! - `POST /api/describe` — `{detections, threshold}` → сводка и описание для порога.

#[path = "../../../src/detector.rs"]
mod detector;

// `AnalysisResult::above` нужен только окну программы; здесь порог применяется в `describe`.
#[allow(dead_code)]
#[path = "../../../src/analysis.rs"]
mod analysis;

use analysis::{Detection, Spectrum};
use axum::extract::{DefaultBodyLimit, Multipart};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use image::DynamicImage;
use serde::{Deserialize, Serialize};

/// Самая длинная сторона превью: снимок показывается в окне браузера, больше не нужно.
const PREVIEW_SIDE: u32 = 2048;
const PREVIEW_QUALITY: u8 = 85;
/// Три снимка микроскопа в TIFF могут весить десятки мегабайт.
const MAX_BODY: usize = 256 * 1024 * 1024;

/// Сколько снимков декодируется одновременно. Один снимок 5440×3648 занимает в памяти
/// около 60 МБ, поэтому на публичном сервере без ограничения память быстро кончится.
/// Остальные запросы ждут очереди.
static HEAVY_WORK: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(2);

#[tokio::main]
async fn main() {
    match detector::Detector::find_models_dir() {
        Ok(dir) => println!("Модель: {}", dir.display()),
        Err(e) => eprintln!("Внимание: {e}"),
    }

    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/preview", post(preview))
        .route("/api/analyze", post(analyze))
        .route("/api/describe", post(describe))
        .layer(DefaultBodyLimit::max(MAX_BODY));

    let port = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8080u16);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .unwrap_or_else(|e| panic!("Не удалось занять порт {port}: {e}"));
    println!("OneGlass API слушает http://0.0.0.0:{port}");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("сервер завершился с ошибкой");
}

/// Ctrl+C локально или SIGTERM от `docker stop`.
async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

// ---------------------------------------------------------------- ошибки

struct ApiError(StatusCode, String);

impl ApiError {
    fn bad_request(msg: impl Into<String>) -> Self {
        Self(StatusCode::BAD_REQUEST, msg.into())
    }
    fn internal(msg: impl Into<String>) -> Self {
        Self(StatusCode::INTERNAL_SERVER_ERROR, msg.into())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(serde_json::json!({ "error": self.1 }))).into_response()
    }
}

// ---------------------------------------------------------------- формат JSON

/// Спектр в JSON: "uv", "green", "red".
#[derive(Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum SpectrumDto {
    Uv,
    Green,
    Red,
}

impl From<Spectrum> for SpectrumDto {
    fn from(s: Spectrum) -> Self {
        match s {
            Spectrum::Uv => Self::Uv,
            Spectrum::Green => Self::Green,
            Spectrum::Red => Self::Red,
        }
    }
}

impl From<SpectrumDto> for Spectrum {
    fn from(s: SpectrumDto) -> Self {
        match s {
            SpectrumDto::Uv => Self::Uv,
            SpectrumDto::Green => Self::Green,
            SpectrumDto::Red => Self::Red,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct DetectionDto {
    spectrum: SpectrumDto,
    class_name: String,
    confidence: f32,
    /// [x_min, y_min, x_max, y_max] в долях 0..1 от размера снимка.
    bbox: [f32; 4],
}

impl From<Detection> for DetectionDto {
    fn from(d: Detection) -> Self {
        Self { spectrum: d.spectrum.into(), class_name: d.class_name, confidence: d.confidence, bbox: d.bbox }
    }
}

impl From<DetectionDto> for Detection {
    fn from(d: DetectionDto) -> Self {
        Self { spectrum: d.spectrum.into(), class_name: d.class_name, confidence: d.confidence, bbox: d.bbox }
    }
}

// ---------------------------------------------------------------- обработчики

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}

#[derive(Serialize)]
struct PreviewResponse {
    /// `data:image/jpeg;base64,...`
    preview: String,
    width: u32,
    height: u32,
}

async fn preview(mut multipart: Multipart) -> Result<Json<PreviewResponse>, ApiError> {
    let mut data = None;
    while let Some(field) = multipart.next_field().await.map_err(|e| ApiError::bad_request(e.body_text()))? {
        if field.name() == Some("file") {
            data = Some(field.bytes().await.map_err(|e| ApiError::bad_request(e.body_text()))?);
        }
    }
    let data = data.ok_or_else(|| ApiError::bad_request("Нет поля file со снимком"))?;

    let _permit = HEAVY_WORK.acquire().await.map_err(|_| ApiError::internal("Сервер останавливается."))?;
    let result = tokio::task::spawn_blocking(move || -> Result<PreviewResponse, String> {
        let img = image::load_from_memory(&data).map_err(|e| e.to_string())?;
        let (width, height) = (img.width(), img.height());
        let small = if width.max(height) > PREVIEW_SIDE { img.thumbnail(PREVIEW_SIDE, PREVIEW_SIDE) } else { img };
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, PREVIEW_QUALITY)
            .encode_image(&small.to_rgb8())
            .map_err(|e| e.to_string())?;
        let b64 = base64::engine::general_purpose::STANDARD.encode(&jpeg);
        Ok(PreviewResponse { preview: format!("data:image/jpeg;base64,{b64}"), width, height })
    })
    .await
    .map_err(|_| ApiError::internal("Обработка снимка аварийно завершилась."))?;

    result.map(Json).map_err(ApiError::bad_request)
}

#[derive(Serialize)]
struct AnalyzeResponse {
    detections: Vec<DetectionDto>,
}

async fn analyze(mut multipart: Multipart) -> Result<Json<AnalyzeResponse>, ApiError> {
    let mut files: [Option<axum::body::Bytes>; 3] = Default::default();
    while let Some(field) = multipart.next_field().await.map_err(|e| ApiError::bad_request(e.body_text()))? {
        let index = match field.name() {
            Some("uv") => 0,
            Some("green") => 1,
            Some("red") => 2,
            _ => continue,
        };
        files[index] = Some(field.bytes().await.map_err(|e| ApiError::bad_request(e.body_text()))?);
    }
    if files.iter().any(Option::is_none) {
        return Err(ApiError::bad_request("Загрузите все три снимка."));
    }

    let _permit = HEAVY_WORK.acquire().await.map_err(|_| ApiError::internal("Сервер останавливается."))?;
    let result = tokio::task::spawn_blocking(move || -> Result<analysis::AnalysisResult, ApiError> {
        let mut images: Vec<DynamicImage> = Vec::with_capacity(3);
        for (data, spectrum) in files.iter().zip(Spectrum::ALL) {
            let data = data.as_ref().expect("проверено выше");
            let img = image::load_from_memory(data).map_err(|e| {
                ApiError::bad_request(format!("Не удалось открыть снимок «{}»: {e}", spectrum.label()))
            })?;
            images.push(img);
        }
        let images: [DynamicImage; 3] = images.try_into().map_err(|_| ApiError::internal("нужно три снимка"))?;
        analysis::analyze(&images).map_err(ApiError::internal)
    })
    .await
    .map_err(|_| ApiError::internal("Анализ аварийно завершился."))??;

    Ok(Json(AnalyzeResponse { detections: result.detections.into_iter().map(Into::into).collect() }))
}

#[derive(Deserialize)]
struct DescribeRequest {
    detections: Vec<DetectionDto>,
    threshold: f32,
}

#[derive(Serialize)]
struct DescribeResponse {
    summary: String,
    description: String,
}

async fn describe(Json(req): Json<DescribeRequest>) -> Result<Json<DescribeResponse>, ApiError> {
    if !(0.0..=1.0).contains(&req.threshold) {
        return Err(ApiError::bad_request("Порог должен быть от 0 до 1"));
    }
    let all: Vec<Detection> = req.detections.into_iter().map(Into::into).collect();
    let shown: Vec<&Detection> = all.iter().filter(|d| d.confidence >= req.threshold).collect();
    Ok(Json(DescribeResponse {
        summary: analysis::describe(&shown),
        description: analysis::description(&shown, req.threshold),
    }))
}
