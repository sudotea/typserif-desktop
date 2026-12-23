<script lang="ts">
  import ConflictModal from "#lib/components/ConflictModal.svelte";
  import MissingFilesModal from "#lib/components/local/MissingFilesModal.svelte";
  import LoginModal from "#lib/components/LoginModal.svelte";
  import SettingsPage from "#lib/components/SettingsPage.svelte";
  import { showActiveAccount } from "#lib/ts/account";
  import { close, dialogs } from "#lib/ts/page/dialogs.svelte";
  import {
    app,
    cancelCollabConflict,
    resolveCollabConflict,
    setStatus,
  } from "#lib/ts/state.svelte";
  import { resolveConflicts, resolveDocumentConflicts } from "#lib/ts/page/cloud-actions";

  const dialog = $derived(dialogs.current);
</script>

{#if dialog.kind === "login"}
  <LoginModal
    serverUrl={app.settings?.server_url ?? ""}
    onsuccess={async () => {
      close();
      await showActiveAccount();
      app.scope = "cloud";
      setStatus("Connected to Typserif");
    }}
    onclose={close}
  />
{:else if dialog.kind === "settings"}
  <SettingsPage initialSection={dialog.section} onclose={close} onsignin={() => (dialogs.current = { kind: "login" })} />
{:else if dialog.kind === "conflicts"}
  <ConflictModal
    conflicts={app.conflicts}
    onresolve={app.documentLink ? resolveDocumentConflicts : resolveConflicts}
    onclose={close}
  />
{:else if dialog.kind === "missing-files"}
  <MissingFilesModal onclose={close} />
{/if}

{#if app.collabConflict}
  <ConflictModal
    conflicts={[app.collabConflict]}
    onresolve={(resolutions) => resolveCollabConflict(resolutions[0]?.content ?? "")}
    onclose={cancelCollabConflict}
  />
{/if}
