import * as api from "#lib/ts/api";
import type { Settings } from "#lib/ts/api";

const FIELDS = ["workspace_root", "server_url", "autosave_seconds", "sync_seconds", "background_sync"] as const;

const ACCOUNT_FIELDS: readonly string[] = ["server_url", "sync_seconds", "background_sync"];

type GeneralSettings = Pick<Settings, (typeof FIELDS)[number]>;

function pickGeneral(settings: Settings | null): GeneralSettings {
  return {
    workspace_root: settings?.workspace_root ?? "",
    server_url: settings?.server_url ?? "",
    autosave_seconds: settings?.autosave_seconds ?? 0,
    sync_seconds: settings?.sync_seconds ?? 0,
    background_sync: settings?.background_sync ?? false,
  };
}

function accountOf(settings: Settings | null) {
  return `${settings?.server_url ?? ""}#${settings?.account_email ?? ""}`;
}

export class GeneralDraft {
  private accountKey: string;
  private saved = $state<GeneralSettings>(pickGeneral(null));
  values = $state<GeneralSettings>(pickGeneral(null));

  constructor(settings: Settings | null) {
    this.accountKey = accountOf(settings);
    this.saved = pickGeneral(settings);
    this.values = pickGeneral(settings);
  }

  get changed() {
    return FIELDS.some((field) => this.values[field] !== this.saved[field]);
  }

  follow(settings: Settings | null) {
    const latest = pickGeneral(settings);
    const isSameAccount = this.accountKey === accountOf(settings);
    const keptFields = FIELDS.filter((field) => this.values[field] !== this.saved[field] && (isSameAccount || !ACCOUNT_FIELDS.includes(field)));
    const edited = Object.fromEntries(keptFields.map((field) => [field, this.values[field]]));
    this.accountKey = accountOf(settings);
    this.saved = latest;
    this.values = { ...latest, ...edited };
  }

  discard() {
    this.values = { ...this.saved };
  }

  async save() {
    const settings = await api.updateSettings({
      workspaceRoot: this.values.workspace_root,
      serverUrl: this.values.server_url,
      autosaveSeconds: this.values.autosave_seconds,
      syncSeconds: this.values.sync_seconds,
      backgroundSync: this.values.background_sync,
    });
    this.saved = pickGeneral(settings);
    this.discard();
  }
}
