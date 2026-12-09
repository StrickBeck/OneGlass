"use client";

import { classColor, shortLabel } from "@/lib/spectra";
import type { DescribeTexts, Detection } from "@/lib/types";

interface Props {
  threshold: number;
  onThreshold: (value: number) => void;
  /** Объекты выше порога; `null` — анализа ещё не было. */
  shown: Detection[] | null;
  texts: DescribeTexts | null;
}

/** Правая панель: порог, сводка, описание и таблица (как `right_panel` в программе). */
export default function RightPanel({ threshold, onThreshold, shown, texts }: Props) {
  return (
    <>
      <h2 className="heading">Результат</h2>

      <label htmlFor="threshold">Порог уверенности:</label>
      <div className="row slider">
        <input
          id="threshold"
          type="range"
          min={0.05}
          max={0.95}
          step={0.01}
          value={threshold}
          onChange={(e) => onThreshold(Number(e.target.value))}
        />
        <span className="value">{Math.round(threshold * 100)}%</span>
      </div>

      {!shown ? (
        <div className="weak">Здесь появятся найденные объекты и описание.</div>
      ) : (
        <>
          <strong>Сводка</strong>
          <p className="text">{texts?.summary ?? "…"}</p>

          <strong>Описание</strong>
          <div className="text description">{texts?.description ?? "…"}</div>

          <hr className="separator" />
          <strong>Объекты ({shown.length})</strong>
          <div className="table-scroll">
            <table className="detections">
              <thead>
                <tr>
                  <th>#</th>
                  <th>Спектр</th>
                  <th>Объект</th>
                  <th>Увер.</th>
                </tr>
              </thead>
              <tbody>
                {shown.map((d, i) => (
                  <tr key={i}>
                    <td>{i + 1}</td>
                    <td>{shortLabel(d.spectrum)}</td>
                    <td style={{ color: classColor(d.class_name) }}>{d.class_name}</td>
                    <td>{Math.round(d.confidence * 100)}%</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </>
      )}
    </>
  );
}
