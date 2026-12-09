"use client";

import { useEffect, useRef, useState } from "react";
import { classColor, SPECTRA } from "@/lib/spectra";
import type { Detection, Slot } from "@/lib/types";

interface Props {
  slots: (Slot | null)[];
  selected: number;
  onSelect: (index: number) => void;
  /** Объекты выше порога по всем спектрам; `null` — анализа ещё не было. */
  shown: Detection[] | null;
}

/** Центр: вкладки спектров и снимок с рамками (как `central_panel` в программе). */
export default function ImageView({ slots, selected, onSelect, shown }: Props) {
  const areaRef = useRef<HTMLDivElement>(null);
  const [area, setArea] = useState({ w: 0, h: 0 });
  /** Настоящий размер превью; хранится вместе с адресом, чтобы не взять размер прошлого снимка. */
  const [loaded, setLoaded] = useState<{ src: string; w: number; h: number } | null>(null);

  useEffect(() => {
    const el = areaRef.current;
    if (!el) return;
    const observer = new ResizeObserver(([entry]) =>
      setArea({ w: entry.contentRect.width, h: entry.contentRect.height }),
    );
    observer.observe(el);
    return () => observer.disconnect();
  }, []);

  const slot = slots[selected];
  const spectrum = SPECTRA[selected];
  const boxes = shown?.filter((d) => d.spectrum === spectrum.key) ?? [];
  const natural = slot && loaded?.src === slot.preview ? loaded : null;

  // Вписываем фото в доступную область с сохранением пропорций.
  const scale = natural ? Math.min(area.w / natural.w, area.h / natural.h) : 0;
  const size = natural ? { width: natural.w * scale, height: natural.h * scale } : undefined;

  return (
    <div className="center">
      <div className="tabs">
        {SPECTRA.map((s, i) => {
          const count = shown?.filter((d) => d.spectrum === s.key).length;
          return (
            <button key={s.key} className={`tab${i === selected ? " selected" : ""}`} onClick={() => onSelect(i)}>
              {count === undefined ? s.label : `${s.label} (${count})`}
            </button>
          );
        })}
      </div>
      <hr className="separator" />

      <div className="image-area" ref={areaRef}>
        {!slot ? (
          <div className="placeholder weak">Фото для этого спектра не загружено</div>
        ) : (
          <div className={`photo${size ? "" : " measuring"}`} style={size}>
            <img
              key={slot.preview}
              src={slot.preview}
              alt={`Снимок: ${spectrum.label}`}
              onLoad={(e) =>
                setLoaded({ src: slot.preview, w: e.currentTarget.naturalWidth, h: e.currentTarget.naturalHeight })
              }
            />
            {natural &&
              boxes.map((d, i) => {
                const [x0, y0, x1, y1] = d.bbox;
                const color = classColor(d.class_name);
                return (
                  <div
                    key={i}
                    className="box"
                    style={{
                      left: `${x0 * 100}%`,
                      top: `${y0 * 100}%`,
                      width: `${(x1 - x0) * 100}%`,
                      height: `${(y1 - y0) * 100}%`,
                      outlineColor: color,
                    }}
                  >
                    <span className="box-label" style={{ color }}>
                      {d.class_name} {Math.round(d.confidence * 100)}%
                    </span>
                  </div>
                );
              })}
          </div>
        )}
      </div>
    </div>
  );
}
