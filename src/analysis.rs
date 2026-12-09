//! Анализ пробы: распознавание объектов (RF-DETR) + текстовое описание.
//!
//! Описание собирается по готовому шаблону из чисел детекции,
//! без языковой модели: мгновенно и без лишних файлов.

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

/// Ниже этой средней уверенности описание советует перепроверить пробу вручную.
const LOW_CONFIDENCE: f32 = 0.5;

/// Русское склонение после числа: 1 объект, 2 объекта, 5 объектов.
fn plural<'a>(n: usize, one: &'a str, few: &'a str, many: &'a str) -> &'a str {
    match (n % 10, n % 100) {
        (_, 11..=14) => many,
        (1, _) => one,
        (2..=4, _) => few,
        _ => many,
    }
}

/// Готовое описание пробы словами (3–5 предложений) по объектам, видным при пороге.
/// Только числа из детекции: без новых объектов и без выводов о безопасности воды.
pub fn description(detections: &[&Detection], threshold: f32) -> String {
    let pct = threshold * 100.0;
    if detections.is_empty() {
        return format!(
            "При пороге уверенности {pct:.0}% объекты в пробе не найдены. \
             Попробуйте снизить порог или проверьте, что загружены нужные снимки."
        );
    }

    let n = detections.len();
    let mut text = format!(
        "При пороге уверенности {pct:.0}% в пробе найдено {n} {}. ",
        plural(n, "объект", "объекта", "объектов")
    );

    let counts = Spectrum::ALL.map(|s| detections.iter().filter(|d| d.spectrum == s).count());
    let parts: Vec<String> = Spectrum::ALL
        .iter()
        .zip(counts)
        .map(|(s, c)| format!("{} — {c}", s.label().to_lowercase()))
        .collect();
    text += &format!("По снимкам: {}. ", parts.join(", "));

    let mut by_class: BTreeMap<&str, usize> = BTreeMap::new();
    for d in detections {
        *by_class.entry(&d.class_name).or_default() += 1;
    }
    if by_class.len() == 1 {
        let name = by_class.keys().next().expect("один класс");
        text += &format!("Все объекты относятся к классу «{name}». ");
    } else {
        let (name, count) = by_class.iter().max_by_key(|(_, c)| **c).expect("есть классы");
        text += &format!(
            "Найдено {} {}, чаще всего встречается «{name}» ({count} шт.). ",
            by_class.len(),
            plural(by_class.len(), "класс", "класса", "классов")
        );
    }

    let avg = detections.iter().map(|d| d.confidence).sum::<f32>() / n as f32;
    let max = detections.iter().map(|d| d.confidence).fold(0.0, f32::max);
    text += &format!(
        "Средняя уверенность модели {:.0}%, максимальная {:.0}%. ",
        avg * 100.0,
        max * 100.0
    );
    text += if avg < LOW_CONFIDENCE {
        "Уверенность невысокая, поэтому результат стоит перепроверить вручную."
    } else {
        "Это первичный разбор пробы, он не заменяет лабораторный анализ."
    };
    text
}

/// Короткая сводка по классам и спектрам (показывается над описанием).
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

#[cfg(test)]
mod tests {
    use super::*;

    fn det(spectrum: Spectrum, class: &str, confidence: f32) -> Detection {
        Detection { spectrum, class_name: class.into(), confidence, bbox: [0.0; 4] }
    }

    #[test]
    fn plural_forms() {
        let p = |n| plural(n, "объект", "объекта", "объектов");
        assert_eq!(p(1), "объект");
        assert_eq!(p(3), "объекта");
        assert_eq!(p(5), "объектов");
        assert_eq!(p(11), "объектов");
        assert_eq!(p(21), "объект");
        assert_eq!(p(83), "объекта");
    }

    #[test]
    fn empty_sample() {
        let text = description(&[], 0.35);
        assert!(text.contains("35%"));
        assert!(text.contains("не найдены"));
    }

    #[test]
    fn counts_and_confidence() {
        let all = [
            det(Spectrum::Uv, "Класс 1", 0.8),
            det(Spectrum::Uv, "Класс 1", 0.6),
            det(Spectrum::Red, "Класс 1", 0.7),
        ];
        let refs: Vec<&Detection> = all.iter().collect();
        let text = description(&refs, 0.5);
        assert!(text.contains("найдено 3 объекта"));
        assert!(text.contains("ультрафиолет — 2, зелёный — 0, красный — 1"));
        assert!(text.contains("Все объекты относятся к классу «Класс 1»"));
        assert!(text.contains("Средняя уверенность модели 70%, максимальная 80%"));
        assert!(text.contains("не заменяет лабораторный анализ"));
    }

    #[test]
    fn low_confidence_asks_for_manual_check() {
        let all = [det(Spectrum::Green, "A", 0.3), det(Spectrum::Green, "B", 0.4)];
        let refs: Vec<&Detection> = all.iter().collect();
        let text = description(&refs, 0.2);
        assert!(text.contains("Найдено 2 класса"));
        assert!(text.contains("перепроверить вручную"));
    }
}
