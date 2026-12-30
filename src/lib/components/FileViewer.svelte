<script lang="ts">
  import { untrack } from "svelte";
  import { matchesSearch, type SearchItem, type SearchState } from "#lib/ts/search-filters";
  import Icon from "@iconify/svelte";
  import { localCreateItems, localImportItems } from "#lib/ts/page/create-items";
  import { openLocalDrawing } from "#lib/ts/drawing/open.svelte";
  import { openLocalFile } from "#lib/ts/file-page.svelte";
  import { openLocalPdf } from "#lib/ts/pdf-page.svelte";
  import { pdfThumbnail } from "#lib/ts/pdf";
  import { dialogs } from "#lib/ts/page/dialogs.svelte";
  import { localActions } from "#lib/ts/local-actions";
  import * as api from "#lib/ts/api";
  import { loadInParallel } from "#lib/ts/load-in-parallel";
  import type { BrowseEntry } from "#lib/ts/api";
  import TextMatches from "./search/TextMatches.svelte";
  import { driveSearch } from "#lib/ts/drive-search.svelte";
  import ActionMenu from "./drive/ActionMenu.svelte";
  import DriveHeader from "./drive/DriveHeader.svelte";
  import WorkspaceMenu from "./drive/WorkspaceMenu.svelte";
  import { workspaceMenuGroups } from "#lib/ts/page/workspace-menu";
  import { revealItemInDir } from "@tauri-apps/plugin-opener";
  import EmptyState from "./drive/EmptyState.svelte";
  import FilterBar from "./drive/FilterBar.svelte";
  import SectionTitle from "./drive/SectionTitle.svelte";
  import LocalFolderCard from "./local/LocalFolderCard.svelte";
  import LocalListView from "./local/LocalListView.svelte";
  import LocalTileCard from "./local/LocalTileCard.svelte";
  import { isContainer } from "#lib/ts/local-entries";
  import { isEditableTextPath } from "#lib/ts/editor/file-kind";
  import LocalSelectionActions from "./local/LocalSelectionActions.svelte";
  import SelectionArea from "./drive/SelectionArea.svelte";
  import { EntrySelection } from "#lib/ts/selection/entry-selection.svelte";
  import { ItemDrag } from "#lib/ts/selection/item-drag.svelte";
  import { refreshMirrorFolder } from "#lib/ts/mirror";
  import TagPickerModal from "./cloud/TagPickerModal.svelte";
  import { deviceTagLibrary, deviceTagNames, deviceTagsByPath, loadDeviceTags } from "#lib/ts/device-tags";
  import type { TagTarget } from "#lib/ts/tag-library";
  import { describeItems } from "#lib/ts/bulk";
  import { canMoveInto, moveEntries } from "#lib/ts/local-bulk";
  import {
    allSortOptions,
    defaultViewFilters,
    readStoredPreference,
    sortByFilters,
    writeStoredPreference,
    type ViewFilters,
    type ViewMode,
  } from "#lib/ts/view-filters";
  import {
    app,
    breadcrumbs,
    browseTo,
    openTarget,
    refreshEntries,
    setError,
    shortcutForPath,
  } from "#lib/ts/state.svelte";

  interface Props {
    onnewproject: () => void;
    onnewfromtemplate: () => void;
    onnewdocument: () => void;
    onupload: () => void;
    onrename: (entry: BrowseEntry) => void;
    ondelete: (entry: BrowseEntry) => void;
    onlink: (entry: BrowseEntry) => void;
    onsavetocloud: (entry: BrowseEntry) => void;
    oninstallpackage: (entry: BrowseEntry) => void;
    ongit: (entry: BrowseEntry) => void;
    onviewfile: (paths: string[], index: number) => void;
  }

  let {
    onnewproject,
    onnewfromtemplate,
    onnewdocument,
    onupload,
    onrename,
    ondelete,
    onlink,
    onsavetocloud,
    oninstallpackage,
    ongit,
    onviewfile,
  }: Props = $props();

  const FILTERS_KEY = "typst-desktop-local-filters";
  const VIEW_MODE_KEY = "typst-desktop-local-view-mode";

  const MENU_WIDTH = 208;

  let menu = $state<{ entry: BrowseEntry; x: number; y: number } | null>(null);
  let workspaceMenu = $state<{ x: number; y: number } | null>(null);
  let nestedEntries = $state<BrowseEntry[] | null>(null);
  let filters = $state<ViewFilters>(readStoredPreference(FILTERS_KEY, defaultViewFilters));
  let viewMode = $state<ViewMode>(readStoredPreference(VIEW_MODE_KEY, "grid"));

  $effect(() => writeStoredPreference(FILTERS_KEY, filters));
  $effect(() => writeStoredPreference(VIEW_MODE_KEY, viewMode));

  const MAX_SEARCH_THUMBNAILS = 60;
  const searching = $derived(driveSearch.active);
  const searchedEntries = $derived(searching ? (nestedEntries ?? app.entries) : app.entries);

  $effect(() => {
    app.entries;
    if (!searching) {
      nestedEntries = null;
      return;
    }
    let cancelled = false;
    api.searchEntries().then(
      (found) => {
        if (!cancelled) nestedEntries = found;
      },
      (error) => {
        if (!cancelled) setError(error);
      },
    );
    return () => {
      cancelled = true;
    };
  });

  function parentLabel(entry: BrowseEntry) {
    if (!searching) return "";
    const parent = entry.path.includes("/") ? entry.path.slice(0, entry.path.lastIndexOf("/")) : "";
    const shortcut = shortcutForPath(entry.path);
    if (!shortcut) return parent ? `In Workspace/${parent}` : "In Workspace";
    const inside = parent.slice(shortcut.browse_path.length).replace(/^\//, "");
    return inside ? `In ${shortcut.name}/${inside}` : `In ${shortcut.name}`;
  }

  function openContextMenu(event: MouseEvent, entry: BrowseEntry) {
    event.preventDefault();
    event.stopPropagation();
    menu = { entry, x: event.clientX, y: event.clientY };
  }

  function openWorkspaceMenu(event: MouseEvent) {
    event.preventDefault();
    if ((event.target as HTMLElement).closest("input, select, textarea")) return;
    menu = null;
    workspaceMenu = { x: event.clientX, y: event.clientY };
  }

  async function showInFileManager() {
    try {
      await revealItemInDir(await api.absolutePath(app.currentDir));
    } catch (error) {
      setError(error);
    }
  }

  function toggleMenu(event: MouseEvent, entry: BrowseEntry) {
    event.stopPropagation();
    if (menu?.entry.path === entry.path) {
      menu = null;
      return;
    }
    const bounds = (event.currentTarget as HTMLElement).getBoundingClientRect();
    menu = { entry, x: bounds.right - MENU_WIDTH, y: bounds.bottom + 4 };
  }

  function actionsFor(entry: BrowseEntry) {
    return localActions(entry, {
      signedIn: Boolean(app.account),
      open: activate,
      uploadProject: onlink,
      saveDocument: onsavetocloud,
      installPackage: oninstallpackage,
      openGit: ongit,
      turnIntoProject: (entry: BrowseEntry) => (dialogs.current = { kind: "turn-into-project", entry }),
      rename: onrename,
      editTags: (entry: BrowseEntry) => (tagTarget = { kind: entry.kind, id: entry.path, name: entry.name }),
      remove: ondelete,
    });
  }

  const createItems = localCreateItems();
  const importItems = localImportItems();

  const trail = $derived(breadcrumbs());
  const headerTitle = $derived(trail.at(-1)?.name ?? "Workspace");
  const inShortcut = $derived(shortcutForPath(app.currentDir) !== null);
  const crumbs = $derived([
    ...(inShortcut ? [] : [{ key: "", label: "Workspace", icon: "mdi:home-outline" }]),
    ...trail.map((folder, index) => ({
      key: folder.path,
      label: folder.name,
      icon: inShortcut && index === 0 ? "mdi:folder-outline" : undefined,
    })),
  ]);

  function searchItem(entry: BrowseEntry): SearchItem {
    const states: SearchState[] = ["device"];
    if (entry.cloud_project_id || entry.cloud_linked) states.push("cloud");
    if (entry.sync_state === "pending") states.push("pending");
    return { name: entry.name, kind: entry.kind, modified: entry.modified, size: entry.size, states, tags: deviceTagNames(entry.path) };
  }

  const visibleEntries = $derived.by(() => {
    void $deviceTagsByPath;
    return sortByFilters(
      searchedEntries.filter((entry) => matchesSearch(searchItem(entry), driveSearch.tokens, driveSearch.text, "local")),
      filters,
      (entry) => entry,
    );
  });
  const visibleContainers = $derived(visibleEntries.filter(isContainer));
  const visibleDocuments = $derived(visibleEntries.filter((entry) => !isContainer(entry)));

  let thumbs = $state<Record<string, { kind: string; data: string }>>({});

  $effect(() => {
    const shown = searching ? visibleDocuments.slice(0, MAX_SEARCH_THUMBNAILS) : visibleDocuments;
    const pending = untrack(() => shown.filter((entry) => !thumbs[entry.path]));
    let cancelled = false;

    loadInParallel(pending, () => !cancelled, async ({ path, modified }) => {
      const result = api.isPdfPath(path) ? await pdfThumbnail(path, modified) : await api.thumbnail(path);
      if (!cancelled) thumbs[path] = result;
    });

    return () => {
      cancelled = true;
    };
  });

  const viewablePaths = $derived(
    visibleEntries
      .filter((entry) => entry.kind === "file" && api.isImagePath(entry.path))
      .map((entry) => entry.path),
  );

  function viewFile(path: string) {
    onviewfile(viewablePaths, viewablePaths.indexOf(path));
  }

  async function changeFolderColor(entry: BrowseEntry, color: string | null) {
    if (color === entry.color) return;
    try {
      await api.setFolderColor(entry.path, color);
      await refreshEntries();
    } catch (error) {
      setError(error);
    }
  }

  function colorSetterFor(entry: BrowseEntry) {
    if (entry.kind !== "folder") return null;
    return (color: string | null) => changeFolderColor(entry, color);
  }

  function activate(entry: BrowseEntry) {
    if (entry.kind === "folder") {
      browseTo(entry.path);
    } else if (entry.kind === "project" || entry.kind === "document" || isEditableTextPath(entry.path)) {
      openTarget(entry.path);
    } else if (entry.kind === "drawing") {
      openLocalDrawing(entry.path);
    } else if (api.isPdfPath(entry.path)) {
      openLocalPdf(entry.path);
    } else if (api.isImagePath(entry.path)) {
      viewFile(entry.path);
    } else {
      openLocalFile(entry.path);
    }
  }

  const selection = new EntrySelection();
  let tagTarget = $state<TagTarget | null>(null);

  loadDeviceTags();

  $effect(() => {
    void app.account;
    untrack(() => refreshMirrorFolder());
  });

  const orderedPaths = $derived((viewMode === "list" ? visibleEntries : [...visibleContainers, ...visibleDocuments]).map((entry) => entry.path));
  const selectedEntries = $derived(visibleEntries.filter((entry) => selection.has(entry.path)));
  const selectionFor = (entry: BrowseEntry) => selection.itemSelection(entry.path, () => orderedPaths);
  const entriesAt = (paths: string[]) => visibleEntries.filter((entry) => paths.includes(entry.path));

  const workspaceGroups = $derived(
    workspaceMenuGroups({
      canCreate: true,
      uploadLabel: "Import files",
      upload: onupload,
      createItems,
      selectAll: driveSearch.documentText === null && orderedPaths.length > 0 ? () => selection.selectAll(orderedPaths) : null,
      refresh: refreshEntries,
      extraActions: [{ label: "Show in file manager", icon: "mdi:folder-open-outline", run: showInFileManager }],
    }),
  );

  const itemDrag = new ItemDrag(selection, {
    canDrop: canMoveInto,
    drop: async (paths, destination) => {
      await moveEntries(entriesAt(paths), destination);
      selection.clear();
    },
  });
</script>

{#snippet actions(entry: BrowseEntry)}
  <button
    class="icon-btn"
    aria-label="Actions for {entry.name}"
    aria-haspopup="menu"
    aria-expanded={menu?.entry.path === entry.path}
    onclick={(event) => toggleMenu(event, entry)}
    onkeydown={(event) => event.stopPropagation()}
  >
    <Icon icon="mdi:dots-vertical" class="text-lg" />
  </button>
{/snippet}

{#snippet controls()}
  <FilterBar bind:filters bind:viewMode sortOptions={allSortOptions} />
{/snippet}

<SelectionArea
  {selection}
  {itemDrag}
  keys={orderedPaths}
  place={app.currentDir}
  enabled={driveSearch.documentText === null}
  describe={(paths) => describeItems(entriesAt(paths))}
  oncontextmenu={openWorkspaceMenu}
>
  <DriveHeader
    title={headerTitle}
    {crumbs}
    dropTarget={itemDrag.target}
    uploadLabel="Import"
    {createItems}
    {importItems}
    controls={driveSearch.documentText === null ? controls : undefined}
    onnavigate={browseTo}
    {onupload}
  />

  {#if driveSearch.documentText !== null}
    <TextMatches query={driveSearch.documentText} />
  {:else if app.entries.length === 0}
    <EmptyState
      icon={app.currentDir === "" ? "mdi:text-box-plus-outline" : "mdi:folder-open-outline"}
      heading={app.currentDir === "" ? "Start your first document" : "This folder is empty"}
      message="Create a document, project or folder, or import files to use in your Typst documents."
    >
      <button class="btn btn-primary" onclick={onnewdocument}>New document</button>
      <button class="btn btn-secondary" onclick={onnewproject}>New project</button>
      <button class="btn btn-secondary" onclick={onnewfromtemplate}>From template</button>
    </EmptyState>
  {:else if visibleEntries.length === 0}
    <EmptyState icon="mdi:magnify-remove-outline" heading="No matches" message="Nothing here matches your search." />
  {:else if viewMode === "list"}
    <LocalListView
      entries={visibleEntries}
      dropTarget={itemDrag.target}
      {actions}
      onactivate={activate}
      oncontextmenu={openContextMenu}
      {selectionFor}
    />
  {:else}
    {#if visibleContainers.length > 0}
      <section class="mb-8">
        <SectionTitle title="Folders & projects" />
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3 2xl:grid-cols-4">
          {#each visibleContainers as entry (entry.path)}
            <LocalFolderCard
              {entry}
              location={parentLabel(entry)}
              dropActive={itemDrag.target === entry.path}
              {actions}
              onactivate={activate}
              oncontextmenu={openContextMenu}
              selection={selectionFor(entry)}
            />
          {/each}
        </div>
      </section>
    {/if}

    {#if visibleDocuments.length > 0}
      <section>
        <SectionTitle title="Files" />
        <div class="grid grid-cols-1 gap-4 sm:grid-cols-2 md:grid-cols-3 xl:grid-cols-4 2xl:grid-cols-5">
          {#each visibleDocuments as entry (entry.path)}
            <LocalTileCard
              {entry}
              location={parentLabel(entry)}
              thumbnail={thumbs[entry.path] ?? null}
              {actions}
              onactivate={activate}
              oncontextmenu={openContextMenu}
              selection={selectionFor(entry)}
            />
          {/each}
        </div>
      </section>
    {/if}
  {/if}
</SelectionArea>

{#if tagTarget}
  <TagPickerModal target={tagTarget} library={deviceTagLibrary} onclose={() => (tagTarget = null)} />
{/if}

{#if workspaceMenu}
  {#key workspaceMenu}
    <WorkspaceMenu groups={workspaceGroups} x={workspaceMenu.x} y={workspaceMenu.y} onclose={() => (workspaceMenu = null)} />
  {/key}
{/if}

<LocalSelectionActions {selection} entries={selectedEntries} />

{#if menu}
  {const { entry, x, y } = $derived(menu)}
  {#key menu}
    <ActionMenu
      actions={actionsFor(entry)}
      {x}
      {y}
      color={entry.color}
      onsetcolor={colorSetterFor(entry)}
      onclose={() => (menu = null)}
    />
  {/key}
{/if}
