<script lang="ts">
  import { untrack } from "svelte";
  import TagPickerModal from "./TagPickerModal.svelte";
  import RecentRow from "./RecentRow.svelte";
  import { library } from "#lib/ts/library.svelte";
  import { cloudTagLibrary, loadTags, tagPickerStore } from "#lib/ts/tags";
  import { loadInParallel } from "#lib/ts/load-in-parallel";
  import Icon from "@iconify/svelte";
  import * as api from "#lib/ts/api";
  import { describeItems } from "#lib/ts/bulk";
  import { canMoveInto, moveEntries } from "#lib/ts/cloud-bulk";
  import { EntrySelection } from "#lib/ts/selection/entry-selection.svelte";
  import { ItemDrag } from "#lib/ts/selection/item-drag.svelte";
  import { cloudImagePreview } from "#lib/ts/cloud-image-previews";
  import { cloudCardImages, type CardImageLoader } from "#lib/ts/markdown-card-images";
  import { isMarkdownPath } from "#lib/ts/editor/file-kind";
  import { cloudMarkdownPreview } from "#lib/ts/cloud-markdown-previews";
  import type { CloudFile, CloudFolder } from "#lib/ts/api";
  import {
    cloudSortOptions,
    defaultCloudFilters,
    documentEntry,
    drawingEntry,
    fileEntry,
    folderEntry,
    matchesSearch,
    projectEntry,
    sortEntries,
    type CloudEntry,
    type CloudFilters,
    type CloudHandlers,
    type ViewMode,
  } from "#lib/ts/cloud-entries";
  import {
    app,
    cloudBreadcrumbs,
    linkedDocument,
    linkedProject,
    openCloudFolder,
    openTarget,
    refreshCloud,
    setError,
  } from "#lib/ts/state.svelte";
  import { driveSearch } from "#lib/ts/drive-search.svelte";
  import { cloudCreateItems } from "#lib/ts/page/create-items";
  import type { CloudItem } from "#lib/ts/cloud-items";
  import { duplicateCloudItem } from "#lib/ts/page/cloud-actions";
  import { dialogs } from "#lib/ts/page/dialogs.svelte";
  import { openCloudDrawing } from "#lib/ts/drawing/open.svelte";
  import { teamIcon } from "#lib/ts/team-icons";
  import type { ShareItem } from "#lib/ts/sharing";
  import { cloudSearch } from "#lib/ts/cloud-search.svelte";
  import { cloudStars } from "#lib/ts/cloud-stars.svelte";
  import { activeCloudSpace, canChangeActiveSpace } from "#lib/ts/cloud-spaces";
  import { readStoredPreference, writeStoredPreference } from "#lib/ts/view-filters";
  import ActionMenu from "../drive/ActionMenu.svelte";
  import DriveHeader from "../drive/DriveHeader.svelte";
  import WorkspaceMenu from "../drive/WorkspaceMenu.svelte";
  import { workspaceMenuGroups } from "#lib/ts/page/workspace-menu";
  import EmptyState from "../drive/EmptyState.svelte";
  import FilterBar from "../drive/FilterBar.svelte";
  import CloudTextMatches from "../search/CloudTextMatches.svelte";
  import ShareModal from "../sharing/ShareModal.svelte";
  import SelectionArea from "../drive/SelectionArea.svelte";
  import CloudSelectionActions from "./CloudSelectionActions.svelte";
  import IncomingTransfers from "./IncomingTransfers.svelte";
  import ItemDetailsModal from "./ItemDetailsModal.svelte";
  import CloudListView from "./CloudListView.svelte";
  import CloudPreview from "./CloudPreview.svelte";
  import CloudRowCard from "./CloudRowCard.svelte";
  import SectionTitle from "../drive/SectionTitle.svelte";
  import CloudTileCard from "./CloudTileCard.svelte";

  interface Props {
    ondownloaddocument: (documentId: string, title: string) => void;
    onremovedownload: (path: string) => void;
    ondownloadfile: (fileId: string, name: string) => void;
    onopenfile: (fileId: string, name: string) => void;
    ondeletefile: (fileId: string) => void;
    onuploadfile: () => void;
    onrenamefile: (file: CloudFile) => void;
    oncloneproject: (cloudProjectId: string, name: string) => void;
    ondeleteproject: (cloudProjectId: string) => void;
    onpublishproject: (cloudProjectId: string, name: string) => void;
    ondeletedocument: (documentId: string) => void;
    onnewcloudproject: () => void;
    onnewclouddocument: () => void;
    onrenamecloudfolder: (folder: CloudFolder) => void;
    ondeletecloudfolder: (folder: CloudFolder) => void;
    onsignin: () => void;
  }

  let {
    ondownloaddocument,
    onremovedownload,
    ondownloadfile,
    onopenfile,
    ondeletefile,
    onuploadfile,
    onrenamefile,
    oncloneproject,
    ondeleteproject,
    onpublishproject,
    ondeletedocument,
    onnewcloudproject,
    onnewclouddocument,
    onrenamecloudfolder,
    ondeletecloudfolder,
    onsignin,
  }: Props = $props();

  const FILTERS_KEY = "typst-desktop-cloud-filters";
  const VIEW_MODE_KEY = "typst-desktop-cloud-view-mode";

  let filters = $state<CloudFilters>(readStoredPreference(FILTERS_KEY, defaultCloudFilters));
  let viewMode = $state<ViewMode>(readStoredPreference(VIEW_MODE_KEY, "grid"));
  let menu = $state<{ entry: CloudEntry; x: number; y: number } | null>(null);
  let inspecting = $state<CloudItem | null>(null);
  let workspaceMenu = $state<{ x: number; y: number } | null>(null);
  let sharing = $state<ShareItem | null>(null);
  let previewing = $state<{ kind: "document" | "project"; id: string; name: string } | null>(null);
  let thumbnails = $state<Record<string, { kind: string; data: string }>>({});
  let filePreviews = $state<Record<string, { kind: string; data: string }>>({});

  $effect(() => writeStoredPreference(FILTERS_KEY, filters));
  $effect(() => writeStoredPreference(VIEW_MODE_KEY, viewMode));

  $effect(() => {
  const cardImages = new Map<string, CardImageLoader>();
    if (app.account) untrack(() => {
      refreshCloud();
      loadTags();
    });
  });

  const handlers: CloudHandlers = {
    openFolder: (folder) => openCloudFolder(folder.id),
    openLocal: (path) => openTarget(path),
    downloadDocument: (documentId, title) => ondownloaddocument(documentId, title),
    removeDownload: (path) => onremovedownload(path),
    deleteDocument: (documentId) => ondeletedocument(documentId),
    openDrawing: (drawing) => openCloudDrawing(drawing.id, drawing.title, drawing.role),
    cloneProject: (projectId, name) => oncloneproject(projectId, name),
    deleteProject: (projectId) => ondeleteproject(projectId),
    publishProject: (projectId, name) => onpublishproject(projectId, name),
    renameFolder: (folder) => onrenamecloudfolder(folder),
    deleteFolder: (folder) => ondeletecloudfolder(folder),
    setFolderColor: (folder, color) => changeFolderColor(folder.id, color),
    downloadFile: (fileId, name) => ondownloadfile(fileId, name),
    openFile: (fileId, name) => onopenfile(fileId, name),
    renameFile: (file) => onrenamefile(file),
    renameItem: (item) => (dialogs.current = { kind: "rename-cloud-item", item }),
    duplicateItem: duplicateCloudItem,
    showDetails: (item) => (inspecting = item),
    deleteFile: (fileId) => ondeletefile(fileId),
    share: (item) => (sharing = item),
    preview: (kind, id, name) => (previewing = { kind, id, name }),
    isStarred: (kind, id) => cloudStars.has(kind, id),
    canDuplicate: canChangeActiveSpace,
    toggleStar: (kind, id) => cloudStars.toggle(kind, id),
    canChangeSpace: () => showActions,
    editTags: (kind, id, name) => tagPickerStore.set({ kind: kind === "drawing" ? "document" : kind, id, name }),
  };

  const inShared = $derived(app.cloudFolder === "shared");
  const folderPath = $derived(inShared ? [] : cloudBreadcrumbs());
  const team = $derived(activeCloudSpace());
  const homeLabel = $derived(team?.name ?? "Home");
  const title = $derived(inShared ? "Shared with me" : (folderPath.at(-1)?.name ?? homeLabel));

  const showActions = $derived(!inShared && canChangeActiveSpace());
  const crumbs = $derived(
    inShared
      ? []
      : [
          { key: "", label: homeLabel, icon: team ? teamIcon(team) : "mdi:home-outline" },
          ...folderPath.map((folder) => ({ key: folder.id, label: folder.name })),
        ],
  );

  const createItems = $derived(cloudCreateItems());

  const searchingDrive = $derived(driveSearch.active && driveSearch.documentText === null && !inShared && app.account !== null);
  const shown = $derived(
    (searchingDrive ? cloudSearch.index : null) ?? {
      folders: app.cloudFolders,
      projects: app.cloudProjects,
      documents: app.cloudDocuments,
      files: app.cloudFiles,
    },
  );

  $effect(() => {
    void app.cloudSpace;
    void app.cloudFolders;
    void app.cloudDocuments;
    void app.cloudFiles;
    if (!searchingDrive) return;
    untrack(() => cloudSearch.load());
    return () => cloudSearch.clear();
  });

  async function openTextMatch(documentId: string, name: string) {
    const linked = linkedDocument(documentId);
    if (linked) await openTarget(linked.path);
    else ondownloaddocument(documentId, name);
  }

  const allEntries = $derived([
    ...shown.folders.map((folder) => folderEntry(folder, handlers)),
    ...shown.projects.map((project) => projectEntry(project, linkedProject(project.id), handlers)),
    ...shown.documents.map((document) => documentEntry(document, linkedDocument(document.id), handlers)),
    ...app.cloudDrawings.map((drawing) => drawingEntry(drawing, handlers)),
    ...shown.files.map((file) => fileEntry(file, handlers)),
  ]);

  const visibleEntries = $derived(
    sortEntries(allEntries.filter((entry) => matchesSearch(entry, driveSearch.tokens, driveSearch.text)), filters),
  );
  const containerEntries = $derived([
    ...visibleEntries.filter((entry) => entry.kind === "folder"),
    ...visibleEntries.filter((entry) => entry.kind === "project"),
  ]);
  const tileEntries = $derived(
    visibleEntries.filter((entry) => entry.kind === "document" || entry.kind === "drawing" || entry.kind === "file"),
  );

  $effect(() => {
    const localPaths = visibleEntries.flatMap((entry) => (entry.localPath ? [entry.localPath] : []));
    const pendingPaths = untrack(() => localPaths.filter((path) => !thumbnails[path]));
    let cancelled = false;

    loadInParallel(pendingPaths, () => !cancelled, async (path) => {
      const result = await api.thumbnail(path);
      if (!cancelled) thumbnails[path] = result;
    });

    return () => {
      cancelled = true;
    };
  });

  async function loadFilePreview(entry: CloudEntry) {
    if (entry.kind !== "file" || filePreviews[entry.id]) return;
    const file = shown.files.find((file) => file.id === entry.id);
    if (!file) return;
    const isMarkdown = isMarkdownPath(file.name);
    if (!isMarkdown && !file.mime_type.startsWith("image/")) return;
    if (isMarkdown) cardImages.set(file.id, cloudCardImages(file));
    const data = await (isMarkdown ? cloudMarkdownPreview(file.id) : cloudImagePreview(file.id)).catch(() => null);
    if (data) filePreviews[file.id] = { kind: isMarkdown ? "markdown" : "image", data };
  }

  function thumbnailFor(entry: CloudEntry) {
    if (entry.kind === "file") return filePreviews[entry.id] ?? null;
    const local = entry.localPath ? thumbnails[entry.localPath] : undefined;
    if (local) return local;
    return entry.thumbnailSvg ? { kind: "svg", data: entry.thumbnailSvg } : null;
  }

  async function changeFolderColor(folderId: string, color: string | null) {
    try {
      const savedColor = await api.cloudSetFolderColor(folderId, color);
      const withColor = (folder: CloudFolder) =>
        folder.id === folderId ? { ...folder, color: savedColor } : folder;
      app.cloudFolders = app.cloudFolders.map(withColor);
      app.cloudFolderTree = app.cloudFolderTree.map(withColor);
    } catch (error) {
      setError(error);
    }
  }

  function showMenu(entry: CloudEntry, x: number, y: number) {
    menu = { entry, x, y };
  }

  function navigate(folderId: string) {
    openCloudFolder(folderId || null);
  }

  const selection = new EntrySelection();
  const selectionEnabled = $derived(app.account !== null && showActions && driveSearch.documentText === null);
  const orderedEntries = $derived([...containerEntries, ...tileEntries]);
  const orderedKeys = $derived(orderedEntries.map((entry) => entry.key));
  const selectedEntries = $derived(orderedEntries.filter((entry) => selection.has(entry.key)));
  const entriesAt = (keys: string[]) => orderedEntries.filter((entry) => keys.includes(entry.key));

  function selectionFor(entry: CloudEntry) {
    return selectionEnabled ? selection.itemSelection(entry.key, () => orderedKeys) : undefined;
  }

  const workspaceGroups = $derived(
    workspaceMenuGroups({
      canCreate: showActions,
      uploadLabel: "Upload files",
      upload: onuploadfile,
      createItems,
      selectAll: selectionEnabled && orderedKeys.length > 0 ? () => selection.selectAll(orderedKeys) : null,
      refresh: refreshCloud,
    }),
  );

  function openWorkspaceMenu(event: MouseEvent) {
    event.preventDefault();
    if (!app.account || (event.target as HTMLElement).closest("input, select, textarea")) return;
    menu = null;
    workspaceMenu = { x: event.clientX, y: event.clientY };
  }

  const itemDrag = new ItemDrag(selection, {
    canDrop: (keys, folderId) => canMoveInto(entriesAt(keys), folderId || null),
    drop: async (keys, folderId) => {
      await moveEntries(entriesAt(keys), folderId || null);
      selection.clear();
    },
  });
</script>

<SelectionArea
  {selection}
  {itemDrag}
  keys={orderedKeys}
  place={`${app.cloudSpace ?? ""}:${app.cloudFolder ?? ""}`}
  enabled={selectionEnabled}
  describe={(keys) => describeItems(entriesAt(keys))}
  oncontextmenu={openWorkspaceMenu}
>
  {#if !app.account}
    <EmptyState
      icon="mdi:cloud-off-outline"
      heading="Not connected"
      message="Connect a Typserif account to sync your documents and projects across devices."
    >
      <button
        class="btn btn-primary"
        onclick={onsignin}
      >
        Sign in
      </button>
    </EmptyState>
  {:else}
    {#snippet controls()}
      <FilterBar bind:filters bind:viewMode sortOptions={cloudSortOptions} />
    {/snippet}

    <DriveHeader
      {title}
      {crumbs}
      {showActions}
      loading={app.cloudLoading}
      dropTarget={itemDrag.target}
      uploadLabel="Upload"
      {createItems}
      importItems={[]}
      {controls}
      onnavigate={navigate}
      onupload={onuploadfile}
    />

    {#if app.cloudOffline}
      <div class="mb-4 flex items-center gap-2 rounded-lg border border-[var(--color-warning)]/30 bg-[var(--color-warning)]/10 px-3 py-2 text-xs text-[var(--color-ink)]">
        <Icon icon="ph:wifi-slash" class="text-sm text-[var(--color-warning)]" />
        Offline. Showing the last synced data.
      </div>
    {/if}

    {#if searchingDrive && cloudSearch.incomplete}
      <p class="mb-4 text-xs text-[var(--color-ink-muted)]">Some folders could not be read, so results may be missing.</p>
    {/if}

    {#if library.showRecent && app.account && app.cloudFolder === null && !driveSearch.active}
      <RecentRow {handlers} />
    {/if}

    {#if driveSearch.documentText !== null}
      <CloudTextMatches query={driveSearch.documentText} sharedOnly={inShared} onopen={openTextMatch} />
    {:else if visibleEntries.length === 0 && (app.cloudLoading || (searchingDrive && cloudSearch.loading))}
      <div class="flex min-h-[45vh] items-center justify-center text-[var(--color-ink-muted)]">
        <Icon icon="ph:circle-notch" class="animate-spin text-2xl" />
      </div>
    {:else if allEntries.length === 0 && inShared}
      <EmptyState
        icon="mdi:account-multiple-outline"
        heading="Nothing shared yet"
        message="Documents and projects other people share with you will appear here."
      />
    {:else if allEntries.length === 0}
      <EmptyState
        icon={app.cloudFolder === null ? "mdi:text-box-plus-outline" : "mdi:folder-open-outline"}
        heading={app.cloudFolder === null ? "Start your first document" : "This folder is empty"}
        message="Create a document, project or folder, or upload files of any kind."
      >
        <button
          class="btn btn-primary"
          onclick={onnewclouddocument}
        >
          New document
        </button>
        <button
          class="btn btn-secondary"
          onclick={onnewcloudproject}
        >
          New project
        </button>
      </EmptyState>
    {:else if visibleEntries.length === 0}
      <EmptyState icon="mdi:magnify-remove-outline" heading="No matches" message="Nothing here matches your search." />
    {:else if viewMode === "list"}
      <CloudListView
        entries={orderedEntries}
        dropTarget={itemDrag.target}
        {selectionFor}
        onmenu={showMenu}
      />
    {:else}
      {#if containerEntries.length > 0}
        <section class="mb-8">
          <SectionTitle title="Folders & projects" />
          <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3 2xl:grid-cols-4">
            {#each containerEntries as entry (entry.key)}
              <CloudRowCard
                {entry}
                dropActive={itemDrag.target === entry.id && entry.kind === "folder"}
                selection={selectionFor(entry)}
                onmenu={showMenu}
              />
            {/each}
          </div>
        </section>
      {/if}

      {#if tileEntries.length > 0}
        <section>
          <SectionTitle title="Files" />
          <div class="grid grid-cols-1 gap-4 sm:grid-cols-2 md:grid-cols-3 xl:grid-cols-4 2xl:grid-cols-5">
            {#each tileEntries as entry (entry.key)}
              <CloudTileCard
                {entry}
                loadImage={filePreviews[entry.id] && cardImages.get(entry.id)}
                thumbnail={thumbnailFor(entry)}
                onvisible={loadFilePreview}
                onmenu={showMenu}
                selection={selectionFor(entry)}
              />
            {/each}
          </div>
        </section>
      {/if}
    {/if}
  {/if}
</SelectionArea>

{#if selectionEnabled}
  <CloudSelectionActions {selection} entries={selectedEntries} rootLabel={homeLabel} />
{/if}

{#if workspaceMenu}
  {#key workspaceMenu}
    <WorkspaceMenu groups={workspaceGroups} x={workspaceMenu.x} y={workspaceMenu.y} onclose={() => (workspaceMenu = null)} />
  {/key}
{/if}

{#if menu}
  <ActionMenu
    actions={menu.entry.actions}
    x={menu.x}
    y={menu.y}
    color={menu.entry.color}
    onsetcolor={menu.entry.setColor}
    onclose={() => (menu = null)}
  />
{/if}

{#if sharing}
  <ShareModal item={sharing} onclose={() => (sharing = null)} />
{#if inspecting}
  <ItemDetailsModal item={inspecting} onclose={() => (inspecting = null)} />
{/if}

{/if}

{#if previewing}
  <CloudPreview item={previewing} onclose={() => (previewing = null)} />
{/if}

{#if $tagPickerStore}
  <TagPickerModal target={$tagPickerStore} library={cloudTagLibrary} onclose={() => tagPickerStore.set(null)} />
{/if}
