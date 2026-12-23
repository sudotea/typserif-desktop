import * as api from "./api";
import { loadImage } from "./thumbnail-image";

const PREVIEW_WIDTH = 640;

const previews = new Map<string, Promise<string>>();
let lastPreview: Promise<unknown> = Promise.resolve();

async function shrink(source: string): Promise<string> {
  const image = await loadImage(source);
  const canvas = document.createElement("canvas");
  const context = canvas.getContext("2d");
  if (!context || image.naturalWidth <= PREVIEW_WIDTH) return source;
  canvas.width = PREVIEW_WIDTH;
  canvas.height = Math.max(1, Math.round((PREVIEW_WIDTH * image.naturalHeight) / image.naturalWidth));
  context.drawImage(image, 0, 0, canvas.width, canvas.height);
  const format = source.startsWith("data:image/jpeg") ? "image/jpeg" : "image/png";
  const picture = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, format));
  return picture ? URL.createObjectURL(picture) : source;
}

export function cloudImagePreview(fileId: string): Promise<string> {
  const known = previews.get(fileId);
  if (known) return known;
  const preview = lastPreview.then(async () => shrink(await api.cloudImageData(fileId)));
  lastPreview = preview.catch(() => null);
  previews.set(fileId, preview);
  preview.catch(() => previews.delete(fileId));
  return preview;
}
