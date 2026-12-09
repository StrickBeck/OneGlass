import type { DescribeTexts, Detection } from "./types";

/** Запросы идут на тот же адрес, Next.js передаёт их Rust-серверу (app/api/[...path]). */

const UNAVAILABLE = "Сервер анализа недоступен.";

async function send(url: string, init: RequestInit): Promise<Response> {
  let res: Response;
  try {
    res = await fetch(url, init);
  } catch (e) {
    if (e instanceof DOMException && e.name === "AbortError") throw e;
    throw new Error(UNAVAILABLE);
  }
  if (!res.ok) {
    let message = `Ошибка сервера (${res.status}).`;
    try {
      const body = await res.json();
      if (typeof body?.error === "string") message = body.error;
    } catch {
      // ответ не JSON — оставляем общее сообщение
    }
    throw new Error(message);
  }
  return res;
}

export async function fetchPreview(file: File): Promise<{ preview: string; width: number; height: number }> {
  const form = new FormData();
  form.append("file", file);
  const res = await send("/api/preview", { method: "POST", body: form });
  return res.json();
}

/** Анализ трёх снимков в порядке УФ, зелёный, красный. */
export async function analyze(files: [File, File, File]): Promise<Detection[]> {
  const form = new FormData();
  form.append("uv", files[0]);
  form.append("green", files[1]);
  form.append("red", files[2]);
  const res = await send("/api/analyze", { method: "POST", body: form });
  const body: { detections: Detection[] } = await res.json();
  return body.detections;
}

/** Анализ примера пробы: оригиналы снимков уже лежат на сервере, ничего не загружаем. */
export async function analyzeDemo(): Promise<Detection[]> {
  const res = await send("/api/demo", { method: "POST" });
  const body: { detections: Detection[] } = await res.json();
  return body.detections;
}

/** Сводка и описание считаются на сервере тем же кодом, что в программе. */
export async function describe(
  detections: Detection[],
  threshold: number,
  signal?: AbortSignal,
): Promise<DescribeTexts> {
  const res = await send("/api/describe", {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ detections, threshold }),
    signal,
  });
  return res.json();
}

export function errorText(e: unknown): string {
  return e instanceof Error ? e.message : String(e);
}
