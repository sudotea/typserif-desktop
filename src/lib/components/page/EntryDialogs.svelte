<script lang="ts">
  import ConfirmModal from "#lib/components/ConfirmModal.svelte";
  import LanguagePicker from "#lib/components/LanguagePicker.svelte";
  import LocalPackageModal from "#lib/components/LocalPackageModal.svelte";
  import PromptModal from "#lib/components/PromptModal.svelte";
  import GitImportModal from "#lib/components/git/GitImportModal.svelte";
  import GitModal from "#lib/components/git/GitModal.svelte";
  import DrawingTemplatePicker from "#lib/components/drawing/DrawingTemplatePicker.svelte";
  import DocumentImportModal from "#lib/components/DocumentImportModal.svelte";
  import { createDrawing } from "#lib/ts/page/drawing-actions";
  import { close, dialogs } from "#lib/ts/page/dialogs.svelte";
  import { languageLabel, sourceExtension } from "#lib/ts/document-language";
  import { linkEntry, saveDocumentToCloud } from "#lib/ts/page/cloud-actions";
  import { createCloudMarkdown, importCloudDocument, importCloudRepository } from "#lib/ts/page/cloud-imports";
  import {
    createDocument,
    createFolder,
    createMarkdownFile,
    createProject,
    deleteEntry,
    gitChanged,
    importDocument,
    importRepository,
    renameEntry,
    turnFolderIntoProject,
  } from "#lib/ts/page/entry-actions";

  const dialog = $derived(dialogs.current);
  let drawingTemplate = $state("blank");
</script>

{#if dialog.kind === "new-project"}
  <PromptModal
    title="New {languageLabel(dialogs.createLanguage)} project"
    label="Project name"
    icon="ph:folder-plus"
    placeholder="My thesis"
    onsubmit={createProject}
    onclose={close}
  >
    <LanguagePicker bind:language={dialogs.createLanguage} />
  </PromptModal>
{:else if dialog.kind === "new-drawing"}
  {const cloud = $derived(dialog.cloud)}
  <PromptModal
    title={cloud ? "New cloud drawing" : "New drawing"}
    label="Drawing name"
    icon="mdi:draw"
    value="Untitled Drawing"
    suffix={cloud ? "" : ".excalidraw"}
    onsubmit={(title) => createDrawing(title, cloud, drawingTemplate)}
    onclose={close}
  >
    <DrawingTemplatePicker bind:template={drawingTemplate} />
  </PromptModal>
{:else if dialog.kind === "import-document"}
  <DocumentImportModal onimport={dialog.cloud ? importCloudDocument : importDocument} onclose={close} />
{:else if dialog.kind === "install-local-package"}
  {const target = $derived(dialog)}
  <LocalPackageModal path={target.entry.path} onclose={close} />
{:else if dialog.kind === "git"}
  {const target = $derived(dialog)}
  <GitModal path={target.path} onchanged={() => gitChanged(target.path)} onclose={close} />
{:else if dialog.kind === "import-git"}
  <GitImportModal cloud={dialog.cloud} onimport={dialog.cloud ? importCloudRepository : importRepository} onclose={close} />
{:else if dialog.kind === "new-folder"}
  <PromptModal
    title="New folder"
    label="Folder name"
    icon="ph:folder-plus"
    onsubmit={createFolder}
    onclose={close}
  />
{:else if dialog.kind === "new-document"}
  <PromptModal
    title="New {languageLabel(dialogs.createLanguage)} document"
    label="Document name"
    icon="ph:file-plus"
    placeholder="notes"
    suffix={sourceExtension(dialogs.createLanguage)}
    onsubmit={createDocument}
    onclose={close}
  >
    <LanguagePicker bind:language={dialogs.createLanguage} />
  </PromptModal>
{:else if dialog.kind === "new-markdown"}
  {const cloud = $derived(dialog.cloud)}
  <PromptModal
    title={cloud ? "New cloud Markdown file" : "New Markdown file"}
    label="File name"
    icon="mdi:language-markdown"
    placeholder="notes"
    suffix=".md"
    onsubmit={cloud ? createCloudMarkdown : createMarkdownFile}
    onclose={close}
  />
{:else if dialog.kind === "rename-entry"}
  {const target = $derived(dialog)}
  <PromptModal
    title="Rename"
    label="New name"
    value={target.entry.name}
    confirmLabel="Rename"
    onsubmit={(name) => renameEntry(target.entry, name)}
    onclose={close}
  />
{:else if dialog.kind === "delete-entry"}
  {const target = $derived(dialog)}
  <ConfirmModal
    title="Delete"
    message="'{target.entry.name}' will be permanently removed from this device."
    onconfirm={() => deleteEntry(target.entry)}
    onclose={close}
  />
{:else if dialog.kind === "turn-into-project"}
  {const target = $derived(dialog)}
  <ConfirmModal
    title="Turn into a project"
    message="'{target.entry.name}' becomes a project with everything inside it. Documents in it stop syncing on their own; their cloud copies are kept."
    confirmLabel="Turn into a project"
    onconfirm={() => turnFolderIntoProject(target.entry)}
    onclose={close}
  />
{:else if dialog.kind === "link-entry"}
  {const target = $derived(dialog)}
  <ConfirmModal
    title="Upload to cloud"
    message="A new cloud project will be created for '{target.entry.name}' and its files uploaded."
    confirmLabel="Upload"
    onconfirm={() => linkEntry(target.entry)}
    onclose={close}
  />
{:else if dialog.kind === "save-document-to-cloud"}
  {const target = $derived(dialog)}
  <PromptModal
    title="Save to cloud"
    label="Document title"
    icon="mdi:cloud-upload"
    value={target.entry.name.replace(/\.(typ|tex)$/i, "")}
    confirmLabel="Save"
    onsubmit={(title) => saveDocumentToCloud(target.entry, title)}
    onclose={close}
  />
{/if}
