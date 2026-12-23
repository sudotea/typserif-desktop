<script lang="ts">
  import Icon from "@iconify/svelte";
  import AccountAvatar from "../AccountAvatar.svelte";
  import MirrorCard from "./MirrorCard.svelte";
  import SavedAccountsCard from "./SavedAccountsCard.svelte";
  import SettingsCard from "./SettingsCard.svelte";
  import SettingsHeader from "./SettingsHeader.svelte";
  import SettingsRow from "./SettingsRow.svelte";
  import ToggleSwitch from "./ToggleSwitch.svelte";
  import { signOut } from "#lib/ts/account";
  import type { GeneralDraft } from "#lib/ts/settings/general-draft.svelte";
  import type { ServerCheck } from "#lib/ts/settings/server-check.svelte";
  import type { SyncFolderDraft } from "#lib/ts/settings/sync-folder-draft.svelte";
  import { app } from "#lib/ts/state.svelte";

  interface Props {
    general: GeneralDraft;
    syncFolder: SyncFolderDraft;
    server: ServerCheck;
    saving: boolean;
    fieldClass: string;
    onsignin: () => void;
  }

  let { general, syncFolder, server, saving, fieldClass, onsignin }: Props = $props();

  const syncOptions = [
    { value: 0, label: "Off" },
    { value: 15, label: "15 seconds" },
    { value: 30, label: "30 seconds" },
    { value: 60, label: "1 minute" },
    { value: 120, label: "2 minutes" },
    { value: 300, label: "5 minutes" },
  ];
</script>

<SettingsHeader title="Account" description="Connect to a Typserif server to sync projects and documents." icon="ph:user-circle" />
<div class="flex flex-col gap-4">
  <SettingsCard>
    <div class="flex items-center gap-3 px-4 py-3">
      <AccountAvatar sizeClass="h-9 w-9 text-sm" />
      <div class="min-w-0 flex-1 text-xs">
        {#if app.account}
          <p class="truncate font-semibold">{app.account.username}</p>
          <p class="truncate text-[var(--color-ink-muted)]">{app.account.email}</p>
        {:else}
          <p class="font-semibold">Not connected</p>
          <p class="text-[var(--color-ink-muted)]">Sign in to sync projects to the cloud.</p>
        {/if}
      </div>
      {#if app.account}
        <button class="btn btn-secondary" onclick={signOut}>
          Sign out
        </button>
      {:else}
        <button class="btn btn-primary" onclick={onsignin}>
          Sign in
        </button>
      {/if}
    </div>
  </SettingsCard>

  <SavedAccountsCard {onsignin} />

  <MirrorCard draft={syncFolder} {saving} />

  <SettingsCard title="Server">
    <SettingsRow label="Typserif server" description={app.settings?.device_token ? "The server of the account you are using. Use Add account to sign in to another server, or sign out to change it." : "The address of your Typserif instance."} stacked>
      <div class="flex w-full flex-col gap-1">
        <input class="{fieldClass} w-full" disabled={Boolean(app.settings?.device_token)} bind:value={general.values.server_url} />
        {#if server.checking}
          <span class="flex items-center gap-1 text-[11px] text-[var(--color-ink-muted)]">
            <Icon icon="ph:circle-notch" class="animate-spin" />
            Checking server version...
          </span>
        {:else if server.status && !server.status.compatible}
          <span class="flex items-center gap-1 text-[11px] text-[var(--color-danger)]">
            <Icon icon="ph:warning-circle" />
            {server.status.message}
          </span>
        {:else if server.status && server.status.compatible}
          <span class="flex items-center gap-1 text-[11px] text-[var(--color-success)]">
            <Icon icon="ph:check-circle" />
            Compatible (server v{server.status.server_version})
          </span>
        {/if}
      </div>
    </SettingsRow>
  </SettingsCard>

  <SettingsCard title={app.account ? `Sync for ${app.account.email}` : "Sync"}>
    <SettingsRow
      label="Automatic sync"
      description="Pulls and pushes cloud-linked projects on a timer when live sync is unavailable. Conflicts pause syncing until resolved."
    >
      <select class={fieldClass} bind:value={general.values.sync_seconds}>
        {#each syncOptions as option}
          <option value={option.value}>{option.label}</option>
        {/each}
      </select>
    </SettingsRow>
    <SettingsRow
      label="Sync changes from other apps"
      description="Watches every cloud-linked project and document while the app is running. Files deleted outside the app stay in the cloud until you open and sync the project."
    >
      <ToggleSwitch label="Sync changes from other apps" checked={general.values.background_sync} onchange={(value) => (general.values.background_sync = value)} />
    </SettingsRow>
  </SettingsCard>
</div>
