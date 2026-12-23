import { save } from "@tauri-apps/plugin-dialog";
import * as api from "#lib/ts/api";
import { fromBase64, toBase64 } from "#lib/ts/base64";
import { PdfConflictError, type PdfStorage } from "#lib/ts/pdf-editor/pdf-storage";
import { isShareFile, storageFor, type ExportedFile } from "#lib/ts/pdf-editor/share-file";

export function workspacePdfStorage(path: string): PdfStorage {
  return storageFor(path, {
    currentVersion: () => api.pdfVersion(path),
    async load() {
      const version = await api.pdfVersion(path);
      return { bytes: await api.readPdf(path), version };
    },
    async save(bytes, version) {
      const saved = await api.replacePdf(path, toBase64(bytes), version);
      if (saved === null) throw new PdfConflictError("This file was changed somewhere else");
      return saved;
    },
  });
}

export function cloudPdfStorage(fileId: string, name: string): PdfStorage {
  return storageFor(name, {
    currentVersion: async () => (await api.cloudReadFile(fileId)).version,
    async load() {
      const { content, version } = await api.cloudReadFile(fileId);
      return { bytes: fromBase64(content).buffer, version };
    },
    async save(bytes, version) {
      const saved = await api.cloudReplaceFile(fileId, toBase64(bytes), version);
      if (saved === null) throw new PdfConflictError("This file was changed somewhere else");
      return saved;
    },
  });
}

export async function saveExportedFile({ name, bytes }: ExportedFile) {
  const filter = isShareFile(name) ? { name: "Typserif file", extensions: ["tys"] } : { name: "PDF document", extensions: ["pdf"] };
  const destination = await save({ defaultPath: name, filters: [filter] });
  if (destination) await api.savePdf(destination, toBase64(bytes));
}
