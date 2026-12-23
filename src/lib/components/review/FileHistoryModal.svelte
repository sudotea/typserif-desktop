<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "@iconify/svelte";
  import type { EditorView } from "@codemirror/view";
  import PromptModal from "#lib/components/PromptModal.svelte";
  import ConfirmModal from "#lib/components/ConfirmModal.svelte";
  import VersionTimeline from "./VersionTimeline.svelte";
  import VersionDiffView from "./VersionDiffView.svelte";
  import VersionPagesView from "./VersionPagesView.svelte";
  import * as api from "#lib/ts/api";
  import { app, setStatus } from "#lib/ts/state.svelte";
  import { canRestoreFiles, currentFileText, restoreFileVersion, toSummary } from "#lib/ts/review/file-history";
  import { diffLines, summarize } from "#lib/ts/review/line-diff";
  import { pagesOfText, type ComparisonView } from "#lib/ts/review/version-pages";
  import { versionDay, versionKindLabels, versionTime, type VersionSummary } from "#lib/ts/review/versions";

  let { view, onclose }: { view: EditorView | null; onclose: () => void } = $props();

  type CompareTarget = "previous" | "current";

  const target = app.target?.path ?? "";
  const canRestore = canRestoreFiles();

  let files = $state<{ path: string; exists: boolean }[]>([]);
  let file = $state(app.activePath ?? app.target?.entrypoint ?? "");
  let versions = $state<VersionSummary[]>([]);
  let selected = $state<VersionSummary | null>(null);
  let texts = $state<{ selected: string; previous: string | null; current: string | null } | null>(null);
  let compareTarget = $state<CompareTarget>("previous");
  let comparisonView = $state<ComparisonView>("text");
  let loading = $state(true);
  let busy = $state(false);
  let naming = $state(false);
  let confirming = $state(false);
  let problem = $state("");

  let sides = $derived.by(() => {
    if (!texts) return null;
    return compareTarget === "current"
      ? { before: texts.selected, after: texts.current, beforeLabel: "This version", afterLabel: "Current file" }
      : { before: texts.previous, after: texts.selected, beforeLabel: "Version before", afterLabel: "This version" };
  });
  let diff = $derived(sides ? diffLines(sides.before ?? "", sides.after ?? "") : []);
  let changes = $derived(summarize(diff));

  function pages(text: string | null) {
    return async () => (text === null ? [] : pagesOfText(file, text));
  }

  async function select(version: VersionSummary | null) {
    selected = version;
    texts = null;
    if (!version) return;
    const previous = versions[versions.findIndex((entry) => entry.id === version.id) + 1];
    try {
      const [selectedText, previousText, current] = await Promise.all([
        api.fileVersionText(Number(version.id)),
        previous ? api.fileVersionText(Number(previous.id)) : null,
        currentFileText(file),
      ]);
      if (selected?.id === version.id) texts = { selected: selectedText, previous: previousText, current };
    } catch (error) {
      problem = api.errorMessage(error);
    }
  }

  async function load() {
    loading = true;
    problem = "";
    const requested = file;
    try {
      const found = (await api.fileVersions(target, requested)).map(toSummary);
      if (requested !== file) return;
      versions = found;
      await select(versions.find((version) => version.id === selected?.id) ?? versions[0] ?? null);
    } catch (error) {
      problem = api.errorMessage(error);
    }
    loading = false;
  }

  function openHistoryOf(path: string) {
    file = path;
    void load();
  }

  async function restore() {
    confirming = false;
    if (!texts) return;
    busy = true;
    try {
      await restoreFileVersion(view, file, texts.selected);
      setStatus(`Restored ${file}`);
      onclose();
    } catch (error) {
      problem = api.errorMessage(error);
    }
    busy = false;
  }

  async function name(label: string) {
    naming = false;
    if (!selected) return;
    await api.nameFileVersion(Number(selected.id), label).catch((error) => (problem = api.errorMessage(error)));
    await load();
  }

  function handleKey(event: KeyboardEvent) {
    if (event.key === "Escape" && !naming && !confirming) onclose();
  }

  onMount(async () => {
    const found = await api.filesWithHistory(target).catch(() => []);
    files = found.some((entry) => entry.path === file) ? found : [{ path: file, exists: true }, ...found];
    await load();
  });
</script>

<svelte:window onkeydown={handleKey} />

<div class="fixed inset-0 z-50 flex flex-col bg-[var(--color-surface-muted)]">
  <header class="flex items-center gap-3 border-b border-[var(--color-line)] bg-[var(--color-surface)] px-4 py-2">
    <button onclick={onclose} class="icon-btn icon-btn-sm" title="Back to the editor" aria-label="Back to the editor">
      <Icon icon="ph:arrow-left" class="text-lg" />
    </button>
    <div class="min-w-0">
      <p class="section-label">History on this device</p>
      <select value={file} onchange={(event) => openHistoryOf(event.currentTarget.value)} aria-label="File" class="field field-sm w-auto max-w-md">
        {#each files as entry (entry.path)}
          <option value={entry.path}>{entry.path}{entry.exists ? "" : " (deleted)"}</option>
        {/each}
      </select>
    </div>
    {#if selected && texts}
      <div class="ml-auto flex items-center gap-2">
        <button onclick={() => (naming = true)} class="btn btn-secondary">
          <Icon icon="ph:tag" class="text-sm" />
          {selected.label ? "Rename" : "Name this version"}
        </button>
        {#if canRestore}
          <button onclick={() => (confirming = true)} disabled={busy} class="btn btn-primary">
            <Icon icon="ph:arrow-counter-clockwise" class="text-sm" />
            Restore this version
          </button>
        {/if}
      </div>
    {/if}
  </header>

  {#if problem}
    <div role="alert" class="border-b border-[var(--color-danger)]/30 bg-[var(--color-danger)]/10 px-4 py-2 text-xs text-[var(--color-danger)]">{problem}</div>
  {/if}

  <div class="flex min-h-0 flex-1">
    <main class="scroll-thin min-h-0 flex-1 overflow-y-auto p-5">
      {#if selected}
        <div class="mb-4 flex flex-wrap items-center gap-3">
          <div class="min-w-0">
            <p class="text-sm font-semibold">{selected.label ?? versionKindLabels[selected.kind]}</p>
            <p class="text-xs text-[var(--color-ink-muted)]">{versionDay(selected)} at {versionTime(selected)}</p>
          </div>
          <div class="ml-auto flex items-center gap-3">
            <span class="text-xs font-semibold text-emerald-600">+{changes.added}</span>
            <span class="text-xs font-semibold text-rose-600">-{changes.removed}</span>
            <select bind:value={comparisonView} aria-label="Show changes as" class="field field-sm w-auto">
              <option value="text">Text</option>
              <option value="pages">Pages</option>
            </select>
            <select bind:value={compareTarget} aria-label="Compare with" class="field field-sm w-auto">
              <option value="previous">Changes in this version</option>
              <option value="current">Compare with current file</option>
            </select>
          </div>
        </div>
        {#if !sides}
          <p class="text-sm text-[var(--color-ink-muted)]">Loading this version...</p>
        {:else if comparisonView === "pages"}
          {#key `${file}:${selected.id}:${compareTarget}`}
            <VersionPagesView loadBefore={pages(sides.before)} loadAfter={pages(sides.after)} beforeLabel={sides.beforeLabel} afterLabel={sides.afterLabel} />
          {/key}
        {:else}
          <VersionDiffView lines={diff} showUnchanged={false} />
        {/if}
      {:else if loading}
        <p class="text-sm text-[var(--color-ink-muted)]">Loading history...</p>
      {:else}
        <div class="empty-state h-full">
          <Icon icon="ph:clock-counter-clockwise" class="text-4xl" />
          <p class="text-sm font-medium">No versions yet</p>
          <p class="max-w-sm text-center text-xs">Versions are kept on this device while you save changes to this file.</p>
        </div>
      {/if}
    </main>
    <aside class="w-80 shrink-0 border-l border-[var(--color-line)] bg-[var(--color-surface)]">
      <VersionTimeline {versions} selectedId={selected?.id ?? null} onSelect={select} />
    </aside>
  </div>
</div>

{#if naming && selected}
  <PromptModal title="Name this version" label="Version name" icon="ph:tag" value={selected.label ?? ""} confirmLabel="Save" onsubmit={name} onclose={() => (naming = false)} />
{/if}

{#if confirming}
  <ConfirmModal
    title="Restore this version"
    message={`${file} will be replaced with this version. The current text is kept in this history.`}
    confirmLabel="Restore"
    onconfirm={restore}
    onclose={() => (confirming = false)}
  />
{/if}
