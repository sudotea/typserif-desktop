<script lang="ts">
  import Icon from "@iconify/svelte";
  import ConfirmModal from "../ConfirmModal.svelte";
  import SettingsRow from "../settings/SettingsRow.svelte";
  import ThemeEditorModal from "./ThemeEditorModal.svelte";
  import YamlUploadButton from "./YamlUploadButton.svelte";
  import { cloneDraft, type CustomTheme, type ThemeDraft } from "#lib/ts/custom-themes";
  import { app, applyColorTheme, setError } from "#lib/ts/state.svelte";
  import { canChangeTheme, currentThemeDraft, downloadTheme, removeTheme, saveTheme } from "#lib/ts/theme-library";

  let editing = $state<{ key?: string; draft: ThemeDraft } | null>(null);
  let removing = $state<CustomTheme | null>(null);

  async function save(draft: ThemeDraft) {
    await saveTheme(draft, editing?.key);
    editing = null;
  }

  async function confirmRemove() {
    const theme = removing;
    removing = null;
    if (theme) await removeTheme(theme).catch(setError);
  }
</script>

<SettingsRow label="Your themes" description="Make a theme or upload a YAML file.">
  <button class="btn btn-primary" onclick={() => (editing = { draft: currentThemeDraft() })}>
    <Icon icon="ph:plus" /> New theme
  </button>
  <YamlUploadButton onload={(draft) => (editing = { draft })} onproblem={(message) => message && setError(message)} />
</SettingsRow>

{#each app.customThemes as theme (theme.key)}
  <div class="flex items-center gap-2 px-4 py-2.5">
    <div class="mr-1 flex shrink-0 overflow-hidden rounded border border-[var(--color-line)]">
      {#each [theme.light, theme.dark] as palette, index (index)}
        <span class="flex h-7 w-7 items-end justify-end p-1" style="background: {palette.surface};">
          <span class="h-2.5 w-2.5 rounded-full" style="background: {palette.accent};"></span>
        </span>
      {/each}
    </div>
    <p class="min-w-0 flex-1 truncate text-[13px] font-medium">{theme.name}</p>
    {#if app.colorTheme === theme.key}
      <span class="text-xs text-[var(--color-accent)]">In use</span>
    {:else}
      <button class="btn btn-secondary" onclick={() => applyColorTheme(theme.key)}>Use</button>
    {/if}
    {#if canChangeTheme(theme)}
      <button class="icon-btn" title="Edit" aria-label="Edit {theme.name}" onclick={() => (editing = { key: theme.key, draft: cloneDraft(theme) })}>
        <Icon icon="mdi:pencil-outline" />
      </button>
    {/if}
    <button class="icon-btn" title="Download YAML" aria-label="Download {theme.name}" onclick={() => downloadTheme(theme).catch(setError)}>
      <Icon icon="mdi:download" />
    </button>
    {#if canChangeTheme(theme)}
      <button class="icon-btn" title="Delete" aria-label="Delete {theme.name}" onclick={() => (removing = theme)}>
        <Icon icon="mdi:trash-can-outline" />
      </button>
    {/if}
  </div>
{/each}

{#if editing}
  <ThemeEditorModal title={editing.key ? "Edit theme" : "New theme"} theme={editing.draft} onsave={save} onclose={() => (editing = null)} />
{/if}

{#if removing}
  <ConfirmModal
    title="Delete theme"
    message="Delete '{removing.name}'? This cannot be undone."
    onconfirm={confirmRemove}
    onclose={() => (removing = null)}
  />
{/if}
