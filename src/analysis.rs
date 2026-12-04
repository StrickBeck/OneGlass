//! Анализ пробы: распознавание объектов (RF-DETR) + текстовое описание.
//!
//! Описание пока собирается по шаблону; позже здесь будет маленькая
//! локальная LLM (GGUF через llama.cpp), которой передаются эти же данные.

use crate::detector::Detector;
use image::DynamicImage;
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

/// Ниже этой оценки детекции не сохраняем вовсе; порог показа задаётся в интерфейсе.
const MIN_STORED_SCORE: f32 = 0.05;

/// Спектр, в котором снято фото.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Spectrum {
    Uv,
    Green,
    Red,
}

impl Spectrum {
    pub const ALL: [Spectrum; 3] = [Spectrum::Uv, Spectrum::Green, Spectrum::Red];

    pub fn label(self) -> &'static str {
        match self {
            Spectrum::Uv => "Ультрафиолет",
            Spectrum::Green => "Зелёный",
            Spectrum::Red => "Красный",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Spectrum::Uv => "УФ",
            Spectrum::Green => "Зел.",
            Spectrum::Red => "Кр.",
        }
    }
}

/// Один найденный объект.
#[derive(Clone, Debug)]
pub struct Detection {
    pub spectrum: Spectrum,
    pub class_name: String,
    pub confidence: f32,
    /// Рамка в долях от размера фото (0..1): [x_min, y_min, x_max, y_max].
    pub bbox: [f32; 4],
}

/// Итог анализа пробы: все детекции с оценкой ≥ `MIN_STORED_SCORE`.
#[derive(Clone, Debug)]
pub struct AnalysisResult {
    pub detections: Vec<Detection>,
}

impl AnalysisResult {
    pub fn above(&self, threshold: f32) -> impl Iterator<Item = &Detection> {
        self.detections.iter().filter(move |d| d.confidence >= threshold)
    }
}

/// Модель загружается один раз, при первом анализе.
static DETECTOR: OnceLock<Result<Mutex<Detector>, String>> = OnceLock::new();

fn detector() -> Result<&'static Mutex<Detector>, String> {
    DETECTOR
        .get_or_init(|| {
            let dir = Detector::find_models_dir()?;
            Detector::load(&dir).map(Mutex::new)
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// Полный анализ трёх снимков (порядок как в `Spectrum::ALL`).
/// Вызывается в фоновом потоке, чтобы окно не зависало.
pub fn analyze(images: &[DynamicImage; 3]) -> Result<AnalysisResult, String> {
    let mut det = detector()?
        .lock()
        .map_err(|_| "Модель недоступна после предыдущей ошибки".to_string())?;

    let mut detections = Vec::new();
    for (img, spectrum) in images.iter().zip(Spectrum::ALL) {
        for raw in det.detect(img, MIN_STORED_SCORE)? {
            let Some(class_name) = det.class_name(raw.class_id) else { continue };
            detections.push(Detection {
                spectrum,
                class_name,
                confidence: raw.score,
                bbox: raw.bbox,
            });
        }
    }
    Ok(AnalysisResult { detections })
}

/// Текстовая сводка для LLM: только факты, без интерпретаций.
pub fn llm_facts(detections: &[&Detection], threshold: f32) -> String {
    let mut text = format!(
        "Порог уверенности: {:.0}%.\nВсего найдено объектов: {}.\n",
        threshold * 100.0,
        detections.len()
    );
    for spectrum in Spectrum::ALL {
        let n = detections.iter().filter(|d| d.spectrum == spectrum).count();
        text += &format!("Снимок «{}»: {n} объектов.\n", spectrum.label());
    }

    let mut by_class: BTreeMap<&str, Vec<&Detection>> = BTreeMap::new();
    for d in detections {
        by_class.entry(&d.class_name).or_default().push(d);
    }
    for (name, list) in by_class {
        let avg = list.iter().map(|d| d.confidence).sum::<f32>() / list.len() as f32;
        let max = list.iter().map(|d| d.confidence).fold(0.0, f32::max);
        let parts: Vec<String> = Spectrum::ALL
            .iter()
            .map(|&s| {
                let n = list.iter().filter(|d| d.spectrum == s).count();
                format!("{} — {n}", s.label())
            })
            .collect();
        text += &format!(
            "Объект «{name}»: {} шт. ({}); средняя уверенность {:.0}%, максимальная {:.0}%.\n",
            list.len(),
            parts.join(", "),
            avg * 100.0,
            max * 100.0
        );
    }
    text
}

/// Короткая сводка по шаблону (показывается всегда, рядом с описанием от LLM).
pub fn describe(detections: &[&Detection]) -> String {
    if detections.is_empty() {
        return "Объекты в пробе не обнаружены.".to_string();
    }

    let mut counts: BTreeMap<&str, BTreeMap<Spectrum, (usize, f32)>> = BTreeMap::new();
    for d in detections {
        let e = counts
            .entry(&d.class_name)
            .or_default()
            .entry(d.spectrum)
            .or_insert((0, 0.0));
        e.0 += 1;
        e.1 += d.confidence;
    }

    let mut text = format!("Всего найдено объектов: {}.\n", detections.len());
    for (name, per_spectrum) in counts {
        let total: usize = per_spectrum.values().map(|(n, _)| n).sum();
        let parts: Vec<String> = per_spectrum
            .iter()
            .map(|(s, (n, conf))| format!("{} — {n} ({:.0}%)", s.short(), conf / *n as f32 * 100.0))
            .collect();
        text += &format!("• {name}: {total} шт. [{}]\n", parts.join(", "));
    }
    text
}
