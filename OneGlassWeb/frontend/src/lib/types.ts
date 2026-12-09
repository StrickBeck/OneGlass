export type SpectrumKey = "uv" | "green" | "red";

/** Один найденный объект — как `Detection` в Rust. */
export interface Detection {
  spectrum: SpectrumKey;
  class_name: string;
  confidence: number;
  /** [x_min, y_min, x_max, y_max] в долях 0..1 от размера снимка. */
  bbox: [number, number, number, number];
}

/** Загруженный снимок одного спектра. */
export interface Slot {
  name: string;
  /** Файл пользователя; у снимка из примера пробы его нет: оригинал лежит на сервере. */
  file: File | null;
  /**
   * Что показывать в окне: blob:-адрес самого файла (JPEG, PNG и т. п. браузер показывает сам),
   * data:-URL превью от сервера (для TIFF) или адрес лёгкого превью примера.
   */
  preview: string;
  /** Снимок из примера пробы (public/demo). */
  demo: boolean;
}

export interface DescribeTexts {
  summary: string;
  description: string;
}
