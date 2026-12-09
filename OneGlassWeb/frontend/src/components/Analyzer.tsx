"use client";

import { useEffect, useMemo, useRef, useState } from "react";
import ImageView from "@/components/ImageView";
import LeftPanel from "@/components/LeftPanel";
import RightPanel from "@/components/RightPanel";
import { analyze, analyzeDemo, describe, errorText, fetchPreview } from "@/lib/api";
import type { DescribeTexts, Detection, Slot } from "@/lib/types";

/**
 * Пример пробы для демонстрации: три снимка одного поля зрения (public/demo).
 * В окне показываются лёгкие превью, а анализ идёт на сервере по оригиналам
 * (/api/demo), поэтому результат совпадает с настольной программой и не нужно
 * гонять 19 МБ через браузер.
 */
const DEMO = [
  { url: "/demo/uv.jpg", preview: "/demo/uv-preview.jpg", name: "радуга пластик не окрашен 10.15 (6).jpg" },
  { url: "/demo/green.jpg", preview: "/demo/green-preview.jpg", name: "радуга пластик не окрашен 10.15 (5).jpg" },
  { url: "/demo/red.jpg", preview: "/demo/red-preview.jpg", name: "радуга пластик не окрашен 10.15 (4).jpg" },
];

/** Форматы, которые браузер показывает сам; остальные (TIFF) превращает в JPEG сервер. */
const BROWSER_IMAGE = /^image\/(jpeg|png|bmp|webp|gif)$/;

/** Освобождает blob:-адрес превью, когда снимок заменяют. */
function releasePreview(slot: Slot | null) {
  if (slot?.preview.startsWith("blob:")) URL.revokeObjectURL(slot.preview);
}

/** Оригинал снимка из примера — нужен, только если пример смешан со своими снимками. */
async function fetchDemoFile(index: number): Promise<File> {
  const d = DEMO[index];
  const res = await fetch(d.url);
  if (!res.ok) throw new Error(`Нет файла примера ${d.url}`);
  return new File([await res.blob()], d.name, { type: "image/jpeg" });
}

/** Сама программа: три панели, как окно настольной OneGlass. */
export default function Analyzer() {
  const [slots, setSlots] = useState<(Slot | null)[]>([null, null, null]);
  const [loading, setLoading] = useState([false, false, false]);
  /** Какой спектр показан в центре. */
  const [selected, setSelected] = useState(0);
  const [error, setError] = useState<string | null>(null);
  /** Все детекции с оценкой ≥ 5 %; порог применяется уже здесь. */
  const [detections, setDetections] = useState<Detection[] | null>(null);
  const [threshold, setThreshold] = useState(0.5);
  const [busy, setBusy] = useState(false);
  const [texts, setTexts] = useState<DescribeTexts | null>(null);

  const shown = useMemo(
    () => detections?.filter((d) => d.confidence >= threshold) ?? null,
    [detections, threshold],
  );

  const setLoadingAt = (index: number, value: boolean) =>
    setLoading((prev) => prev.map((v, i) => (i === index ? value : v)));

  async function loadImage(index: number, file: File) {
    setLoadingAt(index, true);
    try {
      // JPEG и PNG браузер показывает сам: файл уйдёт на сервер один раз, при анализе.
      const preview = BROWSER_IMAGE.test(file.type) ? URL.createObjectURL(file) : (await fetchPreview(file)).preview;
      setSlots((prev) =>
        prev.map((s, i) => {
          if (i !== index) return s;
          releasePreview(s);
          return { name: file.name, file, preview, demo: false };
        }),
      );
      setSelected(index);
      setDetections(null); // старый результат больше не актуален
      setError(null);
    } catch (e) {
      setError(`Не удалось открыть ${file.name}: ${errorText(e)}`);
    } finally {
      setLoadingAt(index, false);
    }
  }

  /** Загружает пример пробы во все три слота: только превью, оригиналы остаются на сервере. */
  function loadDemo() {
    setSlots((prev) => {
      prev.forEach(releasePreview);
      return DEMO.map((d) => ({ name: d.name, file: null, preview: d.preview, demo: true }));
    });
    setSelected(0);
    setDetections(null);
    setError(null);
  }

  // Ссылка /app?demo сразу открывает программу с примером пробы.
  const demoRequested = useRef(false);
  useEffect(() => {
    if (demoRequested.current || !new URLSearchParams(window.location.search).has("demo")) return;
    demoRequested.current = true;
    loadDemo();
    // eslint-disable-next-line react-hooks/exhaustive-deps -- только при открытии страницы
  }, []);

  async function runAnalysis() {
    if (slots.some((s) => s === null)) return;
    const ready = slots as Slot[];
    setBusy(true);
    setError(null);
    setDetections(null);
    try {
      if (ready.every((s) => s.demo)) {
        setDetections(await analyzeDemo());
      } else {
        const files = await Promise.all(ready.map((s, i) => s.file ?? fetchDemoFile(i)));
        setDetections(await analyze(files as [File, File, File]));
      }
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(false);
    }
  }

  // Сводка и описание пересчитываются при смене порога (с небольшой задержкой для ползунка).
  useEffect(() => {
    if (!detections) {
      setTexts(null);
      return;
    }
    const controller = new AbortController();
    const timer = setTimeout(() => {
      describe(detections, threshold, controller.signal)
        .then(setTexts)
        .catch((e) => {
          if (!controller.signal.aborted) setTexts({ summary: "", description: errorText(e) });
        });
    }, 120);
    return () => {
      clearTimeout(timer);
      controller.abort();
    };
  }, [detections, threshold]);

  return (
    <div className="app">
      <aside className="panel left">
        <LeftPanel
          slots={slots}
          loading={loading}
          busy={busy}
          error={error}
          onLoad={loadImage}
          onShow={setSelected}
          onDemo={loadDemo}
          onAnalyze={runAnalysis}
        />
      </aside>
      <main className="panel main">
        <ImageView slots={slots} selected={selected} onSelect={setSelected} shown={shown} />
      </main>
      <aside className="panel right">
        <RightPanel threshold={threshold} onThreshold={setThreshold} shown={shown} texts={texts} />
      </aside>
    </div>
  );
}
