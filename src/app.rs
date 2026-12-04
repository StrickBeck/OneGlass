//! Интерфейс приложения.

use crate::analysis::{self, AnalysisResult, Spectrum};
use eframe::egui::{self, Color32, Rect, Sense, Stroke, StrokeKind, pos2, vec2};
use image::DynamicImage;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};

/// Максимальная сторона превью (большие снимки уменьшаются только для показа).
const MAX_PREVIEW_SIDE: u32 = 4096;

#[derive(Default)]
struct Slot {
    path: Option<PathBuf>,
    image: Option<DynamicImage>,
    texture: Option<egui::TextureHandle>,
}

pub struct AisanaApp {
    slots: [Slot; 3],
    /// Какой спектр показан в центре.
    selected: usize,
    error: Option<String>,
    result: Option<AnalysisResult>,
    /// Минимальная уверенность для показа объекта.
    threshold: f32,
    /// Канал от фонового потока анализа (если анализ идёт).
    pending: Option<Receiver<Result<AnalysisResult, String>>>,
    /// Описание от LLM и порог, для которого оно написано.
    llm_text: Option<Result<String, String>>,
    llm_threshold: Option<f32>,
    llm_pending: Option<Receiver<Result<String, String>>>,
}

impl AisanaApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            slots: Default::default(),
            selected: 0,
            error: None,
            result: None,
            threshold: 0.5,
            pending: None,
            llm_text: None,
            llm_threshold: None,
            llm_pending: None,
        }
    }

    /// Просит LLM описать объекты, которые видны при текущем пороге.
    fn start_llm(&mut self) {
        let Some(result) = &self.result else { return };
        let shown: Vec<_> = result.above(self.threshold).collect();
        let facts = analysis::llm_facts(&shown, self.threshold);
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(crate::llm::describe(&facts));
        });
        self.llm_pending = Some(rx);
        self.llm_text = None;
        self.llm_threshold = Some(self.threshold);
    }

    fn poll_llm(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.llm_pending else { return };
        match rx.try_recv() {
            Ok(r) => {
                self.llm_text = Some(r);
                self.llm_pending = None;
            }
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(150));
            }
            Err(TryRecvError::Disconnected) => {
                self.llm_text = Some(Err("Описание аварийно прервалось.".into()));
                self.llm_pending = None;
            }
        }
    }

    fn load_image(&mut self, ctx: &egui::Context, index: usize) {
        let Some(path) = rfd::FileDialog::new()
            .set_title(format!("Фото: {}", Spectrum::ALL[index].label()))
            .add_filter("Изображения", &["png", "jpg", "jpeg", "tif", "tiff", "bmp"])
            .pick_file()
        else {
            return;
        };

        match image::open(&path) {
            Ok(img) => {
                let preview = if img.width().max(img.height()) > MAX_PREVIEW_SIDE {
                    img.thumbnail(MAX_PREVIEW_SIDE, MAX_PREVIEW_SIDE)
                } else {
                    img.clone()
                };
                let rgba = preview.to_rgba8();
                let color_image = egui::ColorImage::from_rgba_unmultiplied(
                    [rgba.width() as usize, rgba.height() as usize],
                    rgba.as_raw(),
                );
                let texture = ctx.load_texture(
                    format!("spectrum-{index}"),
                    color_image,
                    egui::TextureOptions::LINEAR,
                );

                self.slots[index] = Slot {
                    path: Some(path),
                    image: Some(img),
                    texture: Some(texture),
                };
                self.selected = index;
                self.result = None; // старый результат больше не актуален
                self.error = None;
            }
            Err(e) => self.error = Some(format!("Не удалось открыть {}: {e}", path.display())),
        }
    }

    fn all_loaded(&self) -> bool {
        self.slots.iter().all(|s| s.image.is_some())
    }

    fn start_analysis(&mut self) {
        let images: [DynamicImage; 3] =
            std::array::from_fn(|i| self.slots[i].image.clone().expect("все фото загружены"));
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(analysis::analyze(&images));
        });
        self.pending = Some(rx);
        self.error = None;
        self.result = None;
        self.llm_text = None;
        self.llm_threshold = None;
        self.llm_pending = None;
    }

    fn poll_analysis(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.pending else { return };
        match rx.try_recv() {
            Ok(Ok(result)) => {
                self.result = Some(result);
                self.pending = None;
                self.start_llm();
            }
            Ok(Err(e)) => {
                self.error = Some(e);
                self.pending = None;
            }
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
            Err(TryRecvError::Disconnected) => {
                self.error = Some("Анализ аварийно завершился.".into());
                self.pending = None;
            }
        }
    }

    fn left_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Снимки пробы");
        ui.add_space(8.0);

        for (i, spectrum) in Spectrum::ALL.into_iter().enumerate() {
            ui.group(|ui| {
                ui.set_width(ui.available_width());
                ui.strong(spectrum.label());
                match &self.slots[i].path {
                    Some(p) => {
                        let name = p.file_name().unwrap_or_default().to_string_lossy();
                        ui.label(name.as_ref());
                    }
                    None => {
                        ui.weak("не загружено");
                    }
                }
                ui.horizontal(|ui| {
                    if ui.button("Загрузить…").clicked() {
                        self.load_image(ui.ctx(), i);
                    }
                    if self.slots[i].texture.is_some() && ui.button("Показать").clicked() {
                        self.selected = i;
                    }
                });
            });
            ui.add_space(4.0);
        }

        ui.add_space(12.0);
        let busy = self.pending.is_some();
        let can_run = self.all_loaded() && !busy;
        let button = egui::Button::new("🔬 Анализировать").min_size(vec2(ui.available_width(), 36.0));
        if ui.add_enabled(can_run, button).clicked() {
            self.start_analysis();
        }
        if busy {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Идёт анализ…");
            });
        } else if !self.all_loaded() {
            ui.weak("Загрузите все три снимка.");
        }

        if let Some(err) = &self.error {
            ui.add_space(8.0);
            ui.colored_label(Color32::from_rgb(220, 80, 80), err);
        }
    }

    fn right_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Результат");
        ui.add_space(8.0);

        ui.label("Порог уверенности:");
        ui.add(
            egui::Slider::new(&mut self.threshold, 0.05..=0.95)
                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
        );
        ui.add_space(8.0);

        let Some(result) = &self.result else {
            ui.weak("Здесь появятся найденные объекты и описание.");
            return;
        };
        let shown: Vec<_> = result.above(self.threshold).collect();

        ui.strong("Сводка");
        ui.label(analysis::describe(&shown));

        ui.add_space(8.0);
        ui.strong("Описание (ИИ)");
        let mut refresh = false;
        egui::ScrollArea::vertical()
            .id_salt("description")
            .max_height(200.0)
            .show(ui, |ui| {
                if self.llm_pending.is_some() {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Модель пишет описание…");
                    });
                    ui.weak("Первый запуск загружает модель, это может занять до минуты.");
                } else {
                    match &self.llm_text {
                        Some(Ok(text)) => {
                            ui.label(text);
                        }
                        Some(Err(e)) => {
                            ui.colored_label(Color32::from_rgb(220, 80, 80), e);
                        }
                        None => {
                            ui.weak("Описание ещё не готово.");
                        }
                    }
                    let stale = self.llm_threshold != Some(self.threshold);
                    if stale && self.llm_text.is_some() {
                        ui.weak("Порог изменён — описание относится к старому порогу.");
                    }
                    if ui.button("Обновить описание").clicked() {
                        refresh = true;
                    }
                }
            });

        ui.add_space(8.0);
        ui.separator();
        ui.strong(format!("Объекты ({})", shown.len()));
        egui::ScrollArea::vertical().id_salt("table").show(ui, |ui| {
            egui::Grid::new("detections")
                .striped(true)
                .num_columns(4)
                .show(ui, |ui| {
                    ui.strong("#");
                    ui.strong("Спектр");
                    ui.strong("Объект");
                    ui.strong("Увер.");
                    ui.end_row();
                    for (i, d) in shown.iter().enumerate() {
                        ui.label((i + 1).to_string());
                        ui.label(d.spectrum.short());
                        ui.colored_label(class_color(&d.class_name), &d.class_name);
                        ui.label(format!("{:.0}%", d.confidence * 100.0));
                        ui.end_row();
                    }
                });
        });

        if refresh {
            self.start_llm();
        }
    }

    fn central_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for (i, spectrum) in Spectrum::ALL.into_iter().enumerate() {
                let label = match &self.result {
                    Some(r) => {
                        let n = r.above(self.threshold).filter(|d| d.spectrum == spectrum).count();
                        format!("{} ({n})", spectrum.label())
                    }
                    None => spectrum.label().to_string(),
                };
                ui.selectable_value(&mut self.selected, i, label);
            }
        });
        ui.separator();

        let Some(texture) = &self.slots[self.selected].texture else {
            ui.centered_and_justified(|ui| {
                ui.weak("Фото для этого спектра не загружено");
            });
            return;
        };

        // Вписываем фото в доступную область с сохранением пропорций.
        let tex_size = texture.size_vec2();
        let avail = ui.available_size();
        let scale = (avail.x / tex_size.x).min(avail.y / tex_size.y);
        let (rect, _) = ui.allocate_exact_size(tex_size * scale, Sense::hover());

        let painter = ui.painter_at(rect);
        painter.image(
            texture.id(),
            rect,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );

        // Рамки найденных объектов.
        if let Some(result) = &self.result {
            let spectrum = Spectrum::ALL[self.selected];
            for d in result.above(self.threshold).filter(|d| d.spectrum == spectrum) {
                let [x0, y0, x1, y1] = d.bbox;
                let r = Rect::from_min_max(
                    rect.min + vec2(x0 * rect.width(), y0 * rect.height()),
                    rect.min + vec2(x1 * rect.width(), y1 * rect.height()),
                );
                let color = class_color(&d.class_name);
                painter.rect_stroke(r, 2.0, Stroke::new(2.0, color), StrokeKind::Outside);
                painter.text(
                    r.left_top() - vec2(0.0, 2.0),
                    egui::Align2::LEFT_BOTTOM,
                    format!("{} {:.0}%", d.class_name, d.confidence * 100.0),
                    egui::FontId::proportional(13.0),
                    color,
                );
            }
        }
    }
}

/// Стабильный цвет для каждого класса объектов.
fn class_color(name: &str) -> Color32 {
    const PALETTE: [Color32; 6] = [
        Color32::from_rgb(255, 196, 0),
        Color32::from_rgb(0, 200, 255),
        Color32::from_rgb(255, 90, 160),
        Color32::from_rgb(120, 230, 90),
        Color32::from_rgb(190, 130, 255),
        Color32::from_rgb(255, 140, 60),
    ];
    let hash = name.bytes().fold(0usize, |h, b| h.wrapping_mul(31).wrapping_add(b as usize));
    PALETTE[hash % PALETTE.len()]
}

impl eframe::App for AisanaApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll_analysis(&ctx);
        self.poll_llm(&ctx);

        egui::Panel::left("inputs")
            .resizable(false)
            .exact_size(260.0)
            .show(ui, |ui| self.left_panel(ui));

        egui::Panel::right("results")
            .default_size(300.0)
            .show(ui, |ui| self.right_panel(ui));

        egui::CentralPanel::default().show(ui, |ui| self.central_panel(ui));
    }
}
