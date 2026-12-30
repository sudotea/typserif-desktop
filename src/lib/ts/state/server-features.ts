import * as api from "../api";
import { app } from "./app.svelte";

export type ServerFeature = "drawings" | "references" | "fonts" | "renames" | "drawing-scenes" | "file-replace" | "teams" | "content-tools" | "folder-projects" | "theme-upload";

export function serverHas(feature: ServerFeature) {
  return app.account !== null && app.serverFeatures.includes(feature);
}

export async function refreshServerFeatures() {
  const serverUrl = app.settings?.server_url ?? (await api.getSettings()).server_url;
  app.serverFeatures = await api.cloudCheckCompatibility(serverUrl).then((status) => status.features ?? [], () => []);
}

export async function confirmServerHas(feature: ServerFeature): Promise<boolean> {
  if (!serverHas(feature)) await refreshServerFeatures();
  return serverHas(feature);
}
