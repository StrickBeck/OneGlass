import { readdir, stat } from "node:fs/promises";
import path from "node:path";

/**
 * Папка с установщиками. В Docker сюда монтируется dist/ репозитория Aisana (см. docker-compose.yml),
 * при `npm run dev` берётся та же папка по относительному пути.
 */
const DOWNLOADS_DIR = process.env.DOWNLOADS_DIR ?? path.join(process.cwd(), "..", "..", "dist");

const MSI_NAME = /^OneGlass-(\d+)\.(\d+)\.(\d+)-x64\.msi$/i;

export interface Installer {
  file: string;
  path: string;
  version: string;
  size: number;
}

/** Самый новый `OneGlass-X.Y.Z-x64.msi` в папке установщиков или `null`, если его нет. */
export async function latestInstaller(): Promise<Installer | null> {
  let names: string[];
  try {
    names = await readdir(DOWNLOADS_DIR);
  } catch {
    return null;
  }

  const found: (Installer & { order: number[] })[] = [];
  for (const file of names) {
    const m = MSI_NAME.exec(file);
    if (!m) continue;
    const full = path.join(DOWNLOADS_DIR, file);
    const info = await stat(full).catch(() => null);
    if (!info?.isFile()) continue;
    const order = [Number(m[1]), Number(m[2]), Number(m[3])];
    found.push({ file, path: full, version: order.join("."), size: info.size, order });
  }
  found.sort((a, b) => b.order[0] - a.order[0] || b.order[1] - a.order[1] || b.order[2] - a.order[2]);

  if (found.length === 0) return null;
  const { order: _order, ...newest } = found[0];
  return newest;
}

/** Размер как в Проводнике Windows: двоичные мегабайты. */
export function formatSize(bytes: number): string {
  return `${Math.round(bytes / 2 ** 20)} МБ`;
}
