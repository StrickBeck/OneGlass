// Анализ примера пробы: оригиналы снимков берутся прямо с сервера (public/demo)
// и отправляются Rust-серверу внутри Docker. Браузеру не нужно скачивать
// и снова загружать 19 МБ — кнопка «Загрузить пример пробы» срабатывает за секунды.

import { readFile } from "node:fs/promises";
import path from "node:path";

export const runtime = "nodejs";
export const dynamic = "force-dynamic";

const BACKEND_URL = process.env.BACKEND_URL ?? "http://localhost:8080";
const DEMO_DIR = path.join(process.cwd(), "public", "demo");
const FILES = [
  ["uv", "uv.jpg"],
  ["green", "green.jpg"],
  ["red", "red.jpg"],
] as const;

export async function POST(): Promise<Response> {
  const form = new FormData();
  try {
    for (const [field, name] of FILES) {
      const data = await readFile(path.join(DEMO_DIR, name));
      form.append(field, new Blob([new Uint8Array(data)], { type: "image/jpeg" }), name);
    }
  } catch {
    return Response.json({ error: "Пример пробы не найден на сервере." }, { status: 500 });
  }

  try {
    const res = await fetch(`${BACKEND_URL}/api/analyze`, { method: "POST", body: form, cache: "no-store" });
    return new Response(res.body, {
      status: res.status,
      headers: { "content-type": res.headers.get("content-type") ?? "application/json" },
    });
  } catch {
    return Response.json({ error: "Сервер анализа недоступен." }, { status: 502 });
  }
}
