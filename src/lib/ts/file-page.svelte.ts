import * as api from "#lib/ts/api";
import { fromBase64 } from "#lib/ts/base64";
import { app } from "#lib/ts/state.svelte";

export interface OpenFile {
  name: string;
  localPath: string | null;
  cloudId: string | null;
  loadBytes: () => Promise<Uint8Array>;
}

class FilePageState {
  current = $state.raw<OpenFile | null>(null);
}

export const filePage = new FilePageState();

function show(file: OpenFile) {
  filePage.current = file;
  app.view = "file";
}

export function openLocalFile(path: string) {
  show({ name: path.split("/").pop() ?? path, localPath: path, cloudId: null, loadBytes: () => api.readFileBytes(path) });
}

export function openCloudFilePage(fileId: string, name: string) {
  show({ name, localPath: null, cloudId: fileId, loadBytes: async () => fromBase64((await api.cloudReadFile(fileId)).content) });
}

export function closeFilePage() {
  filePage.current = null;
  app.view = "files";
}
