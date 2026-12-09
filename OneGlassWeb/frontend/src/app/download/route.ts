// Скачивание установщика для Windows: отдаёт самый новый MSI из папки установщиков.

import { createReadStream } from "node:fs";
import { Readable } from "node:stream";
import { latestInstaller } from "@/lib/downloads";

export const runtime = "nodejs";
export const dynamic = "force-dynamic";

export async function GET(): Promise<Response> {
  const msi = await latestInstaller();
  if (!msi) {
    return new Response("Установщик OneGlass пока не загружен на сайт.", {
      status: 404,
      headers: { "content-type": "text/plain; charset=utf-8" },
    });
  }

  const body = Readable.toWeb(createReadStream(msi.path)) as unknown as ReadableStream<Uint8Array>;
  return new Response(body, {
    headers: {
      "content-type": "application/x-msi",
      "content-length": String(msi.size),
      "content-disposition": `attachment; filename="${msi.file}"`,
      "cache-control": "no-store",
    },
  });
}
