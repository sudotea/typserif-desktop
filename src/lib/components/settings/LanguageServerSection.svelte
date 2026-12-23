<script lang="ts">
  import SettingsCard from "./SettingsCard.svelte";
  import SettingsHeader from "./SettingsHeader.svelte";
  import { app } from "#lib/ts/state.svelte";

  const lspLabel: Record<string, string> = {
    off: "Off",
    starting: "Starting…",
    on: "Running",
    unavailable: "Unavailable",
  };
</script>

<SettingsHeader title="Language Server" description="Autocomplete, diagnostics and hover help from tinymist." icon="ph:plugs-connected" />
<div class="flex flex-col gap-4">
  <SettingsCard>
    <div class="flex items-center gap-3 px-4 py-3">
      <span
        class="h-2.5 w-2.5 rounded-full
          {app.lspStatus === 'on'
          ? 'bg-[var(--color-success)]'
          : app.lspStatus === 'starting'
            ? 'bg-[var(--color-accent)]'
            : 'bg-[var(--color-ink-muted)]'}"
      ></span>
      <div class="text-xs">
        <p class="font-semibold">{lspLabel[app.lspStatus]}</p>
        <p class="text-[var(--color-ink-muted)]">Reflects the file currently open in the editor.</p>
      </div>
    </div>
    <p class="px-4 py-3 text-xs text-[var(--color-ink-muted)]">
      Typserif Desktop uses <span class="font-medium text-[var(--color-ink)]">tinymist</span>, the official Typst
      language server. It ships with Typserif Desktop; a tinymist on your PATH is used as a fallback.
    </p>
  </SettingsCard>

  {#if app.lspStatus === "unavailable"}
    <div class="rounded-lg border border-[var(--color-danger)]/25 bg-[var(--color-danger)]/8 p-3 text-xs text-[var(--color-danger)]">
      tinymist could not be started. Reinstall Typserif Desktop or install tinymist on your PATH, then reopen the file.
    </div>
  {/if}
</div>
