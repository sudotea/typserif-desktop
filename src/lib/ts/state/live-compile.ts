import { isEditableTextPath, isMarkdownPath } from "../editor/file-kind";
import { recordSentInput, recordShownResult, resetPreviewSync } from "../preview-sync.svelte";
import { LivePreview } from "../preview/live-preview";
import { app } from "./app.svelte";
import { setError } from "./messages";

function liveOverrides(): Record<string, string> | undefined {
  if (!app.dirty || !app.activePath) return undefined;
  return { [app.activePath]: app.editorContent };
}

let livePreview: LivePreview | null = null;
let keptEntrypoint: string | null = null;

export function keepEntrypoint(entrypoint: string | null) {
  keptEntrypoint = entrypoint;
}

export function activeEntrypoint(): string | undefined {
  if (keptEntrypoint) return keptEntrypoint;
  return app.activePath && /\.(typ|tex)$/i.test(app.activePath) ? app.activePath : undefined;
}

export function openLivePreview(path: string) {
  livePreview?.detach();
  resetPreviewSync();
  app.compiling = false;
  const preview: LivePreview = new LivePreview(path, {
    onresult(result, seq) {
      app.compiled = result;
      app.diagnostics = result.diagnostics;
      recordShownResult(seq);
      if (preview.isLatest(seq)) app.compiling = false;
    },
    onfailed(diagnostics, seq) {
      app.diagnostics = diagnostics;
      if (preview.isLatest(seq)) app.compiling = false;
    },
  });
  livePreview = preview;
}

export function closeLivePreview() {
  livePreview?.close();
  livePreview = null;
  resetPreviewSync();
  app.compiling = false;
}

export function isTextOnlyTarget() {
  return app.target?.standalone === true && isEditableTextPath(app.target.entrypoint);
}

export function isPlainTextTarget() {
  return isTextOnlyTarget() && !isMarkdownPath(app.target?.entrypoint ?? "");
}

export async function compile() {
  if (!app.target || !livePreview || isTextOnlyTarget()) return;

  const { seq, finished } = livePreview.compile({
    entrypoint: activeEntrypoint(),
    overrides: liveOverrides(),
  });
  recordSentInput(seq, { targetPath: app.target.path, activePath: app.activePath, editorContent: app.editorContent });
  app.compiling = true;

  try {
    await finished;
  } catch (error) {
    app.compiling = false;
    setError(error);
  }
}

const COMPILE_DEBOUNCE_MS = 100;
let compileTimer: ReturnType<typeof setTimeout> | null = null;

export function scheduleCompile() {
  if (compileTimer) clearTimeout(compileTimer);
  compileTimer = setTimeout(() => {
    compileTimer = null;
    compile();
  }, COMPILE_DEBOUNCE_MS);
}

export function cancelScheduledCompile() {
  if (compileTimer) {
    clearTimeout(compileTimer);
    compileTimer = null;
  }
}
