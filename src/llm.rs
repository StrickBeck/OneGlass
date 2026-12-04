//! Маленькая локальная LLM, которая описывает результаты распознавания словами.
//!
//! Модель (Qwen2.5-1.5B-Instruct, GGUF) запускается через `llama-server` из llama.cpp
//! как фоновый процесс на 127.0.0.1. Интернет не нужен. Модель получает только
//! готовые результаты детекции (текст), саму картинку она не видит.

use serde_json::{Value, json};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const SERVER_EXE: &str = "llm/llama-server.exe";
const MODEL_FILE: &str = "models/qwen2.5-1.5b-instruct-q4_k_m.gguf";
/// Сколько ждать загрузки модели при первом запуске.
const STARTUP_TIMEOUT: Duration = Duration::from_secs(120);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(180);

const SYSTEM_PROMPT: &str = "Ты — помощник лаборанта, который анализирует пробы воды под микроскопом. \
Тебе дают результаты автоматического распознавания объектов на трёх снимках одной пробы: \
в ультрафиолетовом, зелёном и красном свете. Напиши короткое описание для человека на русском языке, \
3–5 предложений. Правила: используй только числа и названия из данных; ничего не придумывай и \
не добавляй объектов, которых нет в данных; не делай выводов о безопасности воды и не ставь диагнозов; \
если средняя уверенность ниже 50%, прямо скажи, что результат стоит перепроверить вручную. \
Пиши простым языком, без списков и заголовков.";

struct Server {
    child: Child,
    port: u16,
}

static SERVER: Mutex<Option<Server>> = Mutex::new(None);

/// Ищет файл рядом с exe, затем в текущей папке.
fn find(rel: &str) -> Result<PathBuf, String> {
    let mut bases = Vec::new();
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(PathBuf::from)) {
        bases.push(dir);
    }
    if let Ok(cwd) = std::env::current_dir() {
        bases.push(cwd);
    }
    bases
        .iter()
        .map(|b| b.join(rel))
        .find(|p| p.is_file())
        .ok_or_else(|| format!("Не найден файл {rel} (искал рядом с программой и в текущей папке)"))
}

fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .proxy(None)
        .http_status_as_error(false)
        .build()
        .into()
}

/// Запускает llama-server, если он ещё не запущен, и ждёт загрузки модели.
fn ensure_server() -> Result<u16, String> {
    let mut guard = SERVER.lock().map_err(|_| "LLM недоступна".to_string())?;
    if let Some(server) = guard.as_mut() {
        if matches!(server.child.try_wait(), Ok(None)) {
            return Ok(server.port);
        }
        *guard = None; // процесс завершился — запустим заново
    }

    let exe = find(SERVER_EXE)?;
    let model = find(MODEL_FILE)?;
    let port = TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .map_err(|e| format!("Нет свободного порта: {e}"))?
        .port();

    let mut cmd = Command::new(&exe);
    cmd.arg("-m")
        .arg(&model)
        .args(["--host", "127.0.0.1", "--port", &port.to_string()])
        .args(["-ngl", "99", "-c", "4096"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Не удалось запустить {}: {e}", exe.display()))?;

    // Ждём, пока /health ответит 200 (во время загрузки модели он отвечает 503).
    let health = format!("http://127.0.0.1:{port}/health");
    let http = agent(Duration::from_secs(2));
    let start = Instant::now();
    loop {
        if let Ok(Some(status)) = child.try_wait() {
            return Err(format!("LLM-сервер завершился при запуске (код {status})"));
        }
        if let Ok(resp) = http.get(&health).call() {
            if resp.status() == 200 {
                break;
            }
        }
        if start.elapsed() > STARTUP_TIMEOUT {
            let _ = child.kill();
            return Err("LLM-сервер не загрузил модель вовремя".into());
        }
        std::thread::sleep(Duration::from_millis(300));
    }

    *guard = Some(Server { child, port });
    Ok(port)
}

/// Просит модель описать результаты. `facts` — текстовая сводка детекций.
pub fn describe(facts: &str) -> Result<String, String> {
    let port = ensure_server()?;
    let body = json!({
        "messages": [
            { "role": "system", "content": SYSTEM_PROMPT },
            { "role": "user", "content": format!("Результаты распознавания:\n{facts}\n\nОпиши, что найдено в пробе.") }
        ],
        "temperature": 0.2,
        "max_tokens": 350
    });

    let mut resp = agent(REQUEST_TIMEOUT)
        .post(&format!("http://127.0.0.1:{port}/v1/chat/completions"))
        .send_json(&body)
        .map_err(|e| format!("Ошибка запроса к LLM: {e}"))?;
    let status = resp.status();
    let value: Value = resp
        .body_mut()
        .read_json()
        .map_err(|e| format!("Непонятный ответ LLM ({status}): {e}"))?;
    if status != 200 {
        return Err(format!("LLM вернула ошибку {status}: {value}"));
    }
    value["choices"][0]["message"]["content"]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "LLM вернула пустой ответ".to_string())
}

/// Останавливает llama-server (вызывается при закрытии приложения).
pub fn shutdown() {
    if let Ok(mut guard) = SERVER.lock() {
        if let Some(mut server) = guard.take() {
            let _ = server.child.kill();
            let _ = server.child.wait();
        }
    }
}
