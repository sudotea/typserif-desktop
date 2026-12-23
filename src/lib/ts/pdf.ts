import * as api from "#lib/ts/api";
import { openPdfBytes, type PdfDocument } from "#lib/ts/pdf-editor/pdf-document";
import { isShareFile, pdfInShareFile } from "#lib/ts/pdf-editor/share-file";

export async function openPdf(path: string): Promise<PdfDocument> {
  const content = await api.readPdf(path);
  return openPdfBytes(isShareFile(path) ? pdfInShareFile(content) : content);
}

const THUMBNAIL_WIDTH = 480;
const thumbnailCache = new Map<string, Promise<{ kind: string; data: string }>>();

async function renderThumbnail(path: string): Promise<{ kind: string; data: string }> {
  const document = await openPdf(path);
  try {
    const page = await document.getPage(1);
    const viewport = page.getViewport({ scale: 1 });
    const scaled = page.getViewport({ scale: THUMBNAIL_WIDTH / viewport.width });
    const canvas = window.document.createElement("canvas");
    canvas.width = Math.round(scaled.width);
    canvas.height = Math.round(scaled.height);
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Could not draw the PDF preview");
    await page.render({ canvas, canvasContext: context, viewport: scaled }).promise;
    return { kind: "image", data: canvas.toDataURL("image/png") };
  } finally {
    await document.destroy();
  }
}

export function pdfThumbnail(path: string, modified: string | null = null): Promise<{ kind: string; data: string }> {
  const key = `${path}:${modified ?? ""}`;
  let pending = thumbnailCache.get(key);
  if (!pending) {
    pending = renderThumbnail(path);
    pending.catch(() => thumbnailCache.delete(key));
    thumbnailCache.set(key, pending);
  }
  return pending;
}
