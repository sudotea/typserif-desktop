import * as api from "../api";
import { initWsSync, restartAutoSync } from "../cloud-sync";
import { app } from "./app.svelte";
import { loadAppearance } from "./appearance";
import { refreshAccount } from "./cloud";
import { setError } from "./messages";
import { browseTo, refreshShortcuts } from "./workspace";

export async function bootstrap() {
  loadAppearance();

  try {
    app.settings = await api.getSettings();
    restartAutoSync();
    await initWsSync();
    if (app.settings?.device_token) {
      api.cloudWsStart().catch(() => {});
    }
    await refreshShortcuts();
    await browseTo("");
    await refreshAccount();
  } catch (error) {
    setError(error);
  }
}
