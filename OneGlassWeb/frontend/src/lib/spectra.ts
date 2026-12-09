import type { SpectrumKey } from "./types";

/** Порядок и подписи как `Spectrum::ALL`, `label()`, `short()` в программе. */
export const SPECTRA: readonly { key: SpectrumKey; label: string; short: string }[] = [
  { key: "uv", label: "Ультрафиолет", short: "УФ" },
  { key: "green", label: "Зелёный", short: "Зел." },
  { key: "red", label: "Красный", short: "Кр." },
];

export function shortLabel(key: SpectrumKey): string {
  return SPECTRA.find((s) => s.key === key)?.short ?? key;
}

const PALETTE = [
  "rgb(255, 196, 0)",
  "rgb(0, 200, 255)",
  "rgb(255, 90, 160)",
  "rgb(120, 230, 90)",
  "rgb(190, 130, 255)",
  "rgb(255, 140, 60)",
];

const MASK64 = (1n << 64n) - 1n;

/**
 * Цвет класса — тот же, что в программе (`class_color` в app.rs):
 * хэш h = h * 31 + байт по UTF-8 с переполнением usize (64 бита).
 */
export function classColor(name: string): string {
  let h = 0n;
  for (const b of new TextEncoder().encode(name)) {
    h = (h * 31n + BigInt(b)) & MASK64;
  }
  return PALETTE[Number(h % BigInt(PALETTE.length))];
}
