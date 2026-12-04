//! Запуск модели RF-DETR (ONNX) через ONNX Runtime.
//!
//! Предобработка и постобработка повторяют библиотеку `rfdetr`:
//! - фото растягивается до 512×512 (билинейно, без сглаживания),
//! - пиксели → 0..1 → нормализация ImageNet (mean/std),
//! - выход: `dets` [1, 300, 4] (cx, cy, w, h в долях 0..1) и
//!   `labels` [1, 300, C] (логиты; оценка = sigmoid),
//! - берутся лучшие пары «кандидат × класс» по оценке (NMS не нужен).

use image::DynamicImage;
use ndarray::Array4;
use ort::session::Session;
use ort::session::builder::GraphOptimizationLevel;
use ort::value::TensorRef;
use std::path::{Path, PathBuf};

const MODEL_FILE: &str = "rfdetr-small.onnx";
const CLASSES_FILE: &str = "classes.txt";
const INPUT_SIZE: usize = 512;
const MEAN: [f32; 3] = [0.485, 0.456, 0.406];
const STD: [f32; 3] = [0.229, 0.224, 0.225];
/// Сколько лучших пар «кандидат × класс» оставлять (как `num_select` в rfdetr).
const NUM_SELECT: usize = 300;

/// Сырая детекция модели (до фильтрации по порогу в интерфейсе).
#[derive(Clone, Debug)]
pub struct RawDetection {
    pub class_id: usize,
    pub score: f32,
    /// [x_min, y_min, x_max, y_max] в долях 0..1.
    pub bbox: [f32; 4],
}

pub struct Detector {
    session: Session,
    /// Имена классов по индексу модели; `None` — класс скрыт (служебный).
    class_names: Vec<Option<String>>,
    _env: ort::environment::Environment,
}

impl Detector {
    /// Ищет папку `models` рядом с exe, затем в текущей папке.
    pub fn find_models_dir() -> Result<PathBuf, String> {
        let mut candidates = Vec::new();
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join("models"));
            }
        }
        if let Ok(cwd) = std::env::current_dir() {
            candidates.push(cwd.join("models"));
        }
        candidates
            .iter()
            .find(|d| d.join(MODEL_FILE).is_file())
            .cloned()
            .ok_or_else(|| {
                let list: Vec<String> = candidates.iter().map(|d| d.display().to_string()).collect();
                format!("Не найден файл модели {MODEL_FILE}. Искал в: {}", list.join("; "))
            })
    }

    pub fn load(models_dir: &Path) -> Result<Self, String> {
        let err = |what: &str, e: &dyn std::fmt::Display| format!("{what}: {e}");

        let env = ort::init()
            .with_name("aisana")
            .build()
            .map_err(|e| err("Не удалось запустить ONNX Runtime", &e))?;

        let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
        let session = Session::builder(&env)
            .map_err(|e| err("ONNX Runtime", &e))?
            .with_optimization_level(GraphOptimizationLevel::Level3)
            .map_err(|e| err("ONNX Runtime", &e))?
            .with_intra_threads(threads)
            .map_err(|e| err("ONNX Runtime", &e))?
            .commit_from_file(models_dir.join(MODEL_FILE))
            .map_err(|e| err("Не удалось загрузить модель", &e))?;

        let class_names = load_class_names(&models_dir.join(CLASSES_FILE));
        Ok(Self {
            session,
            class_names,
            _env: env,
        })
    }

    /// Имя класса для показа; `None`, если класс скрыт.
    pub fn class_name(&self, id: usize) -> Option<String> {
        match self.class_names.get(id) {
            Some(Some(name)) => Some(name.clone()),
            Some(None) => None,
            None => Some(format!("Класс {id}")),
        }
    }

    /// Распознаёт объекты на одном фото. Возвращает все пары с оценкой ≥ `min_score`.
    pub fn detect(&mut self, img: &DynamicImage, min_score: f32) -> Result<Vec<RawDetection>, String> {
        let input = preprocess(img);
        let outputs = self
            .session
            .run(ort::inputs![
                "input" => TensorRef::from_array_view(&input).map_err(|e| e.to_string())?
            ])
            .map_err(|e| format!("Ошибка при работе модели: {e}"))?;

        let (_, boxes) = outputs["dets"]
            .try_extract_tensor::<f32>()
            .map_err(|e| e.to_string())?;
        let (logits_shape, logits) = outputs["labels"]
            .try_extract_tensor::<f32>()
            .map_err(|e| e.to_string())?;
        let num_classes = *logits_shape.last().ok_or("пустой выход модели")? as usize;

        let mut dets: Vec<RawDetection> = logits
            .iter()
            .enumerate()
            .filter_map(|(i, &logit)| {
                let score = sigmoid(logit);
                if score < min_score {
                    return None;
                }
                let (query, class_id) = (i / num_classes, i % num_classes);
                if matches!(self.class_names.get(class_id), Some(None)) {
                    return None; // скрытый (служебный) класс
                }
                let b = &boxes[query * 4..query * 4 + 4];
                let (cx, cy, w, h) = (b[0], b[1], b[2], b[3]);
                Some(RawDetection {
                    class_id,
                    score,
                    bbox: [
                        (cx - w / 2.0).clamp(0.0, 1.0),
                        (cy - h / 2.0).clamp(0.0, 1.0),
                        (cx + w / 2.0).clamp(0.0, 1.0),
                        (cy + h / 2.0).clamp(0.0, 1.0),
                    ],
                })
            })
            .collect();

        dets.sort_by(|a, b| b.score.total_cmp(&a.score));
        dets.truncate(NUM_SELECT);
        Ok(dets)
    }
}

fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

/// Фото → тензор [1, 3, 512, 512], нормализованный как в rfdetr.
/// Билинейная интерполяция как `torch.nn.functional.interpolate(align_corners=False, antialias=False)`.
fn preprocess(img: &DynamicImage) -> Array4<f32> {
    let rgb = img.to_rgb8();
    let (src_w, src_h) = (rgb.width() as usize, rgb.height() as usize);
    let raw = rgb.as_raw();
    let scale_x = src_w as f32 / INPUT_SIZE as f32;
    let scale_y = src_h as f32 / INPUT_SIZE as f32;

    // Заранее считаем пары соседних пикселей и веса по каждой оси.
    let axis = |dst: usize, scale: f32, src_len: usize| -> (usize, usize, f32) {
        let pos = ((dst as f32 + 0.5) * scale - 0.5).max(0.0);
        let i0 = (pos.floor() as usize).min(src_len - 1);
        let i1 = (i0 + 1).min(src_len - 1);
        (i0, i1, pos - i0 as f32)
    };
    let xs: Vec<_> = (0..INPUT_SIZE).map(|x| axis(x, scale_x, src_w)).collect();
    let ys: Vec<_> = (0..INPUT_SIZE).map(|y| axis(y, scale_y, src_h)).collect();

    let mut input = Array4::<f32>::zeros((1, 3, INPUT_SIZE, INPUT_SIZE));
    for (y, &(y0, y1, wy)) in ys.iter().enumerate() {
        for (x, &(x0, x1, wx)) in xs.iter().enumerate() {
            for c in 0..3 {
                let p = |yy: usize, xx: usize| raw[(yy * src_w + xx) * 3 + c] as f32;
                let top = p(y0, x0) * (1.0 - wx) + p(y0, x1) * wx;
                let bottom = p(y1, x0) * (1.0 - wx) + p(y1, x1) * wx;
                let v = (top * (1.0 - wy) + bottom * wy) / 255.0;
                input[[0, c, y, x]] = (v - MEAN[c]) / STD[c];
            }
        }
    }
    input
}

/// Читает `classes.txt`: одна строка — один класс по порядку индексов модели.
/// `#` — комментарий, `-` — скрыть класс.
fn load_class_names(path: &Path) -> Vec<Option<String>> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| (l != "-").then(|| l.to_string()))
        .collect()
}
