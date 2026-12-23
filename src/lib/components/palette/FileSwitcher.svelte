<script lang="ts">
  import { onMount, tick } from "svelte";
  import Icon from "@iconify/svelte";
  import type { EditorView } from "@codemirror/view";
  import * as api from "#lib/ts/api";
  import type { BrowseEntry, FileEntry } from "#lib/ts/api";
  import { paletteItems, type PaletteHeading, type PaletteItem } from "#lib/ts/editor/palette-items";
  import { rankCommands } from "#lib/ts/editor/slash/slash-commands";
  import type { SlashConfig } from "#lib/ts/editor/slash/slash-session";
  import { openWorkspaceEntry, quickActions, targetHeadings, workspaceEntries } from "#lib/ts/page/quick-open";
  import { setError } from "#lib/ts/state.svelte";
  import PaletteShell from "./PaletteShell.svelte";

  interface Props {
    files: FileEntry[];
    openTabs: string[];
    commands: SlashConfig | null;
    view: EditorView | null;
    onopen: (path: string) => void;
    onreveal: (path: string, offset: number) => void;
    onclose: () => void;
  }

  let { files, openTabs, commands, view, onopen, onreveal, onclose }: Props = $props();

  let query = $state("");
  let selectedIndex = $state(0);
  let headings = $state.raw<PaletteHeading[]>([]);
  let entries = $state.raw<BrowseEntry[]>([]);
  const actions = quickActions();
  let filePaths = $derived(files.filter((file) => !file.is_dir).map((file) => file.path));
  let items = $derived(paletteItems({ files: filePaths, openTabs, headings, entries, actions, commandsFor }, query));

  function commandsFor(search: string) {
    if (!commands) return [];
    return rankCommands(commands.fileKind, commands.context, search, false).map(({ command }) => command);
  }

  onMount(() => {
    void targetHeadings().then((found) => (headings = found));
    workspaceEntries().then((found) => (entries = found)).catch(() => {});
  });

  function iconOf(item: PaletteItem) {
    if (item.kind === "command") return item.command.icon;
    if (item.kind === "action") return item.action.icon;
    if (item.kind === "heading") return "ph:text-h";
    if (item.kind === "file") return "ph:file-text";
    if (item.entry.kind === "project") return "ph:folder-simple-star";
    if (item.entry.kind === "drawing") return "ph:scribble-loop";
    return api.isImagePath(item.entry.path) ? "ph:image" : "ph:file-text";
  }

  function labelOf(item: PaletteItem) {
    if (item.kind === "command") return item.command.label;
    if (item.kind === "action") return item.action.label;
    if (item.kind === "heading") return item.heading.title;
    return item.kind === "entry" ? item.entry.name : item.id;
  }

  function detailOf(item: PaletteItem) {
    if (item.kind === "command") return item.command.description;
    if (item.kind === "action") return item.action.description;
    if (item.kind === "heading") return item.heading.file;
    return item.kind === "entry" ? item.entry.path : "";
  }

  $effect(() => {
    void query;
    selectedIndex = 0;
  });

  async function choose(index: number) {
    const item = items[index];
    if (!item) return;
    onclose();
    if (item.kind === "file") {
      onopen(item.id);
      return;
    }
    if (item.kind === "heading") return onreveal(item.heading.file, item.heading.offset);
    if (item.kind === "action") return item.action.run();
    if (item.kind === "entry") {
      await openWorkspaceEntry(item.entry).catch(setError);
      return;
    }
    if (!view || !commands) return;
    await tick();
    view.focus();
    item.command.run(view, commands.context);
  }
</script>

<PaletteShell
  label="Quick open"
  icon="ph:magnifying-glass"
  placeholder="Search files, headings and documents"
  bind:query
  bind:selectedIndex
  resultCount={items.length}
  hint="Type # for headings or / for commands. Enter to open, Esc to close"
  onchoose={choose}
  {onclose}
>
  {#each items as item, index (item.kind + item.id)}
    <button
      role="option"
      aria-selected={index === selectedIndex}
      onmousemove={() => (selectedIndex = index)}
      onclick={() => choose(index)}
      class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-[13px] {index === selectedIndex ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : ''}"
    >
      <Icon icon={iconOf(item)} class="shrink-0 text-sm text-[var(--color-ink-muted)]" />
      <span class="truncate">{labelOf(item)}</span>
      <span class="min-w-0 flex-1 truncate text-xs text-[var(--color-ink-muted)]">{detailOf(item)}</span>
    </button>
  {:else}
    <p class="px-3 py-3 text-center text-sm text-[var(--color-ink-muted)]">No results.</p>
  {/each}
</PaletteShell>
