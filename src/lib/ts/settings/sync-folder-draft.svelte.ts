import {
  DEFAULT_MIRROR_FOLDER,
  addExtraSyncFolders,
  mirrorStatus,
  rememberSyncFolders,
  removeExtraSyncFolder,
  setMirrorFolder,
  type ExtraSyncFolder,
  type MirrorStatus,
} from "#lib/ts/mirror";

function lastPart(location: string) {
  return location.split(/[\\/]/).filter(Boolean).pop() ?? location;
}

export class SyncFolderDraft {
  status = $state<MirrorStatus | null>(null);
  enabled = $state(false);
  folder = $state(DEFAULT_MIRROR_FOLDER);
  extras = $state<ExtraSyncFolder[]>([]);

  private accountKey = "";

  private get added() {
    return this.extras.filter((extra) => !this.status?.extra_folders.some((saved) => saved.location === extra.location));
  }

  private get removed() {
    return (this.status?.extra_folders ?? []).filter((saved) => !this.extras.some((extra) => extra.location === saved.location));
  }

  get changed() {
    if (!this.status) return false;
    if (this.enabled !== (this.status.folder !== null)) return true;
    return this.enabled && (this.folder.trim() !== this.status.folder || this.added.length > 0 || this.removed.length > 0);
  }

  isUnsaved(extra: ExtraSyncFolder) {
    return this.added.includes(extra);
  }

  async refresh() {
    const latest = await mirrorStatus();
    const keepEdits = this.changed;
    this.status = latest;
    rememberSyncFolders(this.status);
    if (!keepEdits) this.discard();
  }

  async showAccount(accountKey: string) {
    if (this.accountKey !== accountKey) this.status = null;
    this.accountKey = accountKey;
    await this.refresh();
  }

  discard() {
    this.enabled = this.status?.folder != null;
    this.folder = this.status?.folder ?? DEFAULT_MIRROR_FOLDER;
    this.extras = [...(this.status?.extra_folders ?? [])];
  }

  addExtras(locations: string[]) {
    const fresh = locations.filter((location) => !this.extras.some((extra) => extra.location === location));
    const restored = (location: string) => this.status?.extra_folders.find((saved) => saved.location === location);
    this.extras = [...this.extras, ...fresh.map((location) => restored(location) ?? { path: "", name: lastPart(location), location, available: true })];
  }

  removeExtra(removed: ExtraSyncFolder) {
    this.extras = this.extras.filter((extra) => extra.location !== removed.location);
  }

  async save() {
    const added = this.added.map((extra) => extra.location);
    const removed = this.removed;
    if (!this.enabled) {
      await setMirrorFolder(null);
    } else {
      for (const extra of removed) await removeExtraSyncFolder(extra.path);
      if (this.folder.trim() !== this.status?.folder) await setMirrorFolder(this.folder);
      if (added.length > 0) await addExtraSyncFolders(added);
    }
    this.status = await mirrorStatus();
    rememberSyncFolders(this.status);
    this.discard();
  }
}
