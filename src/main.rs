// В release-сборке не показывать чёрное окно консоли.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod analysis;
mod app;
mod detector;
mod llm;

fn main() -> eframe::Result {
    // Режим проверки без окна: aisana --detect фото.png
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 3 && args[1] == "--detect" {
        cli_detect(&args[2]);
        return Ok(());
    }

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("OneGlass — анализ микрофотографий образцов воды")
            .with_inner_size([1200.0, 700.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };

    let result = eframe::run_native(
        "OneGlass",
        options,
        Box::new(|cc| Ok(Box::new(app::AisanaApp::new(cc)))),
    );
    llm::shutdown(); // не оставляем llama-server работать после закрытия окна
    result
}

/// Печатает лучшие детекции модели для одного фото (для отладки и сверки с Python).
fn cli_detect(path: &str) {
    let run = || -> Result<(), String> {
        let img = image::open(path).map_err(|e| e.to_string())?;
        let mut det = detector::Detector::load(&detector::Detector::find_models_dir()?)?;
        let start = std::time::Instant::now();
        let dets = det.detect(&img, 0.0)?;
        println!("time_ms {}", start.elapsed().as_millis());
        for d in dets.iter().take(10) {
            let [x0, y0, x1, y1] = d.bbox;
            println!("{} {:.4} {x0:.4} {y0:.4} {x1:.4} {y1:.4}", d.class_id, d.score);
        }
        Ok(())
    };
    if let Err(e) = run() {
        eprintln!("Ошибка: {e}");
    }
}
