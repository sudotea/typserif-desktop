import { ask } from "@tauri-apps/plugin-dialog";
import { isPdfPath } from "#lib/ts/api";
import { canChangeActiveSpace } from "#lib/ts/cloud-spaces";
import { PdfSession } from "#lib/ts/pdf-editor/pdf-session.svelte";
import type { PdfStorage } from "#lib/ts/pdf-editor/pdf-storage";
import { cloudPdfStorage, workspacePdfStorage } from "#lib/ts/pdf-storages";
import { app, closeTarget, openTarget, refreshCloud, refreshEntries, serverHas } from "#lib/ts/state.svelte";

export interface OpenPdf {
  name: string;
  origin: "local" | "cloud";
  canEdit: boolean;
  session: PdfSession;
}

class PdfPageState {
  current = $state.raw<OpenPdf | null>(null);
}

export const pdfPage = new PdfPageState();

function show(name: string, origin: OpenPdf["origin"], canEdit: boolean, storage: PdfStorage) {
  const session = new PdfSession({ storage, author: app.account?.username ?? "", canEdit });
  pdfPage.current = { name, origin, canEdit, session };
  app.view = "pdf";
}

export function openLocalPdf(path: string) {
  show(path.split("/").pop() ?? path, "local", true, workspacePdfStorage(path));
}

export async function openRequestedFile(path: string) {
  if (!isPdfPath(path)) return openTarget(path);
  if (app.view === "editor") await closeTarget();
  openLocalPdf(path);
}

export function openCloudPdf(fileId: string, name: string) {
  show(name, "cloud", serverHas("file-replace") && canChangeActiveSpace(), cloudPdfStorage(fileId, name));
}

export async function closePdfPage(): Promise<boolean> {
  const closing = pdfPage.current;
  if (!closing) return true;
  await closing.session.save();
  if (closing.session.hasUnsavedChanges) {
    const leaves = await ask(`Your latest changes to ${closing.name} are not saved. Leave anyway?`, { title: "Unsaved changes", kind: "warning" });
    if (!leaves) return false;
    closing.session.discardChanges();
  }
  pdfPage.current = null;
  app.view = "files";
  if (closing.origin === "cloud") await refreshCloud();
  else await refreshEntries();
  return true;
}
