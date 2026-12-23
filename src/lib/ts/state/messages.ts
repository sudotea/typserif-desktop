import * as api from "../api";
import { app, type DownloadProgress } from "./app.svelte";

let downloadClearTimer: ReturnType<typeof setTimeout> | null = null;

export function trackDownload(progress: DownloadProgress) {
  if (downloadClearTimer) {
    clearTimeout(downloadClearTimer);
    downloadClearTimer = null;
  }

  app.download = progress;

  if (progress.done) {
    downloadClearTimer = setTimeout(() => {
      app.download = null;
      downloadClearTimer = null;
    }, 1200);
  }
}

const STATUS_VISIBLE_MS = 5000;
const ERROR_VISIBLE_MS = 10000;
let messageTimer: ReturnType<typeof setTimeout> | undefined;

function clearMessagesAfter(delay: number) {
  clearTimeout(messageTimer);
  messageTimer = setTimeout(() => {
    if (app.conflicts.length === 0) clearMessages();
  }, delay);
}

export function setError(error: unknown) {
  app.error = api.errorMessage(error);
  app.status = "";
  clearMessagesAfter(ERROR_VISIBLE_MS);
}

export function setStatus(message: string) {
  app.status = message;
  app.error = "";
  clearMessagesAfter(STATUS_VISIBLE_MS);
}

export function clearMessages() {
  clearTimeout(messageTimer);
  app.status = "";
  app.error = "";
}
