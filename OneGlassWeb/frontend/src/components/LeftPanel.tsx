"use client";

import { SPECTRA } from "@/lib/spectra";
import type { Slot } from "@/lib/types";

const ACCEPT = ".png,.jpg,.jpeg,.tif,.tiff,.bmp";

interface Props {
  slots: (Slot | null)[];
  loading: boolean[];
  busy: boolean;
  error: string | null;
  onLoad: (index: number, file: File) => void;
  onShow: (index: number) => void;
  onDemo: () => void;
  onAnalyze: () => void;
}

/** Левая панель: три снимка пробы и кнопка анализа (как `left_panel` в программе). */
export default function LeftPanel({ slots, loading, busy, error, onLoad, onShow, onDemo, onAnalyze }: Props) {
  const allLoaded = slots.every((s) => s !== null);
  const anyLoading = loading.some(Boolean);
  const canRun = allLoaded && !busy && !anyLoading;

  return (
    <>
      <h2 className="heading">Снимки пробы</h2>

      {SPECTRA.map((spectrum, i) => {
        const slot = slots[i];
        return (
          <section className="group" key={spectrum.key}>
            <strong>{spectrum.label}</strong>
            {loading[i] ? (
              <div className="row">
                <span className="spinner small" /> <span className="weak">загрузка…</span>
              </div>
            ) : slot ? (
              <div className="filename" title={slot.name}>
                {slot.name}
              </div>
            ) : (
              <div className="weak">не загружено</div>
            )}
            <div className="row">
              <label className={`button${busy ? " disabled" : ""}`}>
                Загрузить…
                <input
                  type="file"
                  accept={ACCEPT}
                  hidden
                  disabled={busy}
                  onChange={(e) => {
                    const file = e.target.files?.[0];
                    e.target.value = ""; // чтобы тот же файл можно было выбрать снова
                    if (file) onLoad(i, file);
                  }}
                />
              </label>
              {slot && (
                <button className="button" onClick={() => onShow(i)}>
                  Показать
                </button>
              )}
            </div>
          </section>
        );
      })}

      <button className="button demo" disabled={busy || anyLoading} onClick={onDemo}>
        Загрузить пример пробы
      </button>

      <button className="button analyze" disabled={!canRun} onClick={onAnalyze}>
        🔬 Анализировать
      </button>
      {busy ? (
        <div className="row">
          <span className="spinner" /> Идёт анализ…
        </div>
      ) : (
        !allLoaded && <div className="weak">Загрузите все три снимка.</div>
      )}

      {error && <div className="error">{error}</div>}
    </>
  );
}
