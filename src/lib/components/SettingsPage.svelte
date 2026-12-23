<script lang="ts">
  import Icon from "@iconify/svelte";
  import { onDestroy, untrack } from "svelte";
  import FullPage from "./FullPage.svelte";
  import AboutSection from "./settings/AboutSection.svelte";
  import AccessibilitySection from "./settings/AccessibilitySection.svelte";
  import AccountSection from "./settings/AccountSection.svelte";
  import AppearanceSection from "./settings/AppearanceSection.svelte";
  import CitationsSection from "./settings/CitationsSection.svelte";
  import EditorSection from "./settings/EditorSection.svelte";
  import FilesSection from "./settings/FilesSection.svelte";
  import GitSection from "./settings/GitSection.svelte";
  import HotkeysSection from "./settings/HotkeysSection.svelte";
  import LanguageServerSection from "./settings/LanguageServerSection.svelte";
  import PublicLinksSection from "./settings/PublicLinksSection.svelte";
  import SnippetsSection from "./settings/SnippetsSection.svelte";
  import SystemSection from "./settings/SystemSection.svelte";
  import * as api from "#lib/ts/api";
  import { runMirrorNow } from "#lib/ts/mirror";
  import { GeneralDraft } from "#lib/ts/settings/general-draft.svelte";
  import { sections, type Section } from "#lib/ts/settings/sections";
  import { ServerCheck } from "#lib/ts/settings/server-check.svelte";
  import { SyncFolderDraft } from "#lib/ts/settings/sync-folder-draft.svelte";
  import { app, browseTo, refreshShortcuts, restartAutoSync, setError, setStatus } from "#lib/ts/state.svelte";

  interface Props {
    initialSection?: Section;
    onclose: () => void;
    onsignin: () => void;
  }

  let { initialSection = "files", onclose, onsignin }: Props = $props();

  let section = $state<Section>(untrack(() => initialSection));
  let saving = $state(false);

  const general = new GeneralDraft(untrack(() => app.settings));
  const syncFolder = new SyncFolderDraft();
  const server = new ServerCheck();
  const serverAddress = $derived(general.values.server_url.trim());

  $effect(() => {
    const latest = app.settings;
    untrack(() => general.follow(latest));
  });

  $effect(() => {
    const address = serverAddress;
    untrack(() => server.check(address));
  });

  onDestroy(() => server.stop());

  async function save() {
    saving = true;
    const workspaceChanged = general.values.workspace_root !== app.settings?.workspace_root;
    const syncFolderChanged = syncFolder.changed;
    let problem: unknown = null;
    try {
      if (general.changed) await general.save();
      if (syncFolderChanged) await syncFolder.save();
    } catch (error) {
      problem = error;
      await syncFolder.refresh().catch(() => {});
    }
    try {
      app.settings = await api.getSettings();
      restartAutoSync();
      await refreshShortcuts();
      await browseTo(workspaceChanged ? "" : app.currentDir);
    } catch (error) {
      problem ??= error;
    }
    saving = false;
    if (problem) {
      setError(problem);
      return;
    }
    setStatus("Settings saved");
    if (syncFolderChanged && syncFolder.enabled) runMirrorNow().catch(setError);
  }

  function discard() {
    general.discard();
    syncFolder.discard();
  }

  const savedSections: Section[] = ["files", "account"];
  const hasChanges = $derived(general.changed || syncFolder.changed);
  const showsFooter = $derived(savedSections.includes(section) || hasChanges);

  const fieldClass = "field field-sm h-8 w-auto";
</script>

<FullPage title="Settings" {onclose}>
  <nav class="scroll-thin flex w-60 shrink-0 flex-col gap-1 overflow-y-auto border-r border-[var(--color-line)] bg-[var(--color-surface)] p-3" aria-label="Settings sections">
    {#each sections as item}
      <button
        class="flex h-9 shrink-0 items-center gap-2.5 rounded-md px-3 text-[13px] transition
          {section === item.id
          ? 'bg-[var(--color-accent-soft)] font-medium text-[var(--color-ink)]'
          : 'text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)]'}"
        onclick={() => (section = item.id)}
      >
        <Icon icon={item.icon} class="text-base {section === item.id ? 'text-[var(--color-accent)]' : ''}" />
        {item.label}
      </button>
    {/each}
  </nav>

  <div class="flex min-w-0 flex-1 flex-col">
    <div class="scroll-thin min-h-0 flex-1 overflow-y-auto px-8 py-8">
      <div class="mx-auto w-full max-w-4xl">
        {#if section === "files"}
          <FilesSection {general} {fieldClass} />
        {:else if section === "appearance"}
          <AppearanceSection {fieldClass} />
        {:else if section === "editor"}
          <EditorSection {fieldClass} />
        {:else if section === "accessibility"}
          <AccessibilitySection />
        {:else if section === "account"}
          <AccountSection {general} {syncFolder} {server} {saving} {fieldClass} {onsignin} />
        {:else if section === "citations"}
          <CitationsSection {fieldClass} />
        {:else if section === "snippets"}
          <SnippetsSection {onsignin} />
        {:else if section === "public-links"}
          <PublicLinksSection {onsignin} />
        {:else if section === "git"}
          <GitSection {fieldClass} />
        {:else if section === "system"}
          <SystemSection />
        {:else if section === "lsp"}
          <LanguageServerSection />
        {:else if section === "hotkeys"}
          <HotkeysSection />
        {:else}
          <AboutSection serverVersion={server.versionFor(serverAddress)} />
        {/if}
      </div>
    </div>

    {#if showsFooter}
      <footer class="flex shrink-0 items-center justify-end gap-2 border-t border-[var(--color-line)] bg-[var(--color-surface)] px-8 py-3">
        {#if hasChanges}
          <span class="mr-auto text-xs text-[var(--color-ink-muted)]" role="status">You have unsaved changes.</span>
        {/if}
        <button class="btn btn-secondary" disabled={saving || !hasChanges} onclick={discard}>Discard</button>
        <button class="btn btn-primary" disabled={saving || !hasChanges} onclick={save}>
          {saving ? "Saving..." : "Save"}
        </button>
      </footer>
    {/if}
  </div>
</FullPage>
