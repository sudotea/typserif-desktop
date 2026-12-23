<script lang="ts">
  import type { EditorView } from "@codemirror/view";
  import type { FileEntry } from "#lib/ts/api";
  import { insertText } from "#lib/ts/editor-actions";
  import { insertBlock } from "#lib/ts/editor/insert";
  import { isMarkdownPath } from "#lib/ts/editor/file-kind";
  import { markdownImageSource, typstImageSource } from "#lib/ts/editor/image-sources";
  import { app } from "#lib/ts/state.svelte";
  import { insertDialogStore } from "#lib/ts/editor/insert-dialog";
  import { symbolCategories, type PickerCharacter } from "#lib/ts/editor/symbols";
  import { emojiCategories } from "#lib/ts/editor/emoji";
  import DataTableModal from "#lib/components/data-table/DataTableModal.svelte";
  import { workspaceDataFiles } from "#lib/ts/data-table/workspace-store";
  import InsertImageModal from "./InsertImageModal.svelte";
  import InsertTableModal from "./InsertTableModal.svelte";
  import InsertDocumentModal from "./InsertDocumentModal.svelte";
  import CharacterPickerModal from "./CharacterPickerModal.svelte";
  import TableEditorModal from "./TableEditorModal.svelte";
  import FigureGridModal from "./FigureGridModal.svelte";
  import NotationModal from "./NotationModal.svelte";
  import * as api from "#lib/ts/api";
  import { gridImageSource } from "#lib/ts/editor/figures/grid-images";
  import { buildTableCode, emptyGrid, findTableAt, type FoundTable, type TableGrid } from "#lib/ts/editor/table-grid";

  let { view, targetPath, files, activePath }: {
    view: EditorView | null;
    targetPath: string;
    files: FileEntry[];
    activePath: string | null;
  } = $props();

  let imageSource = $derived(
    app.target && activePath && isMarkdownPath(activePath)
      ? markdownImageSource({ path: targetPath, standalone: app.target.standalone }, activePath)
      : typstImageSource(targetPath),
  );

  function close() {
    insertDialogStore.set(null);
  }

  function insertAsBlock(block: string) {
    if (view) insertBlock(view, block);
    close();
  }

  function pickCharacter(entry: PickerCharacter) {
    insertText(view, entry.character);
  }

  let tableSyntax = $derived<"typst" | "latex">(activePath?.toLowerCase().endsWith(".tex") ? "latex" : "typst");

  async function mathTexts() {
    const extension = tableSyntax === "latex" ? /\.tex$/i : /\.typ$/i;
    const others = app.target?.standalone ? [] : files.filter((file) => !file.is_dir && extension.test(file.path) && file.path !== activePath);
    const texts = await Promise.all(others.map((file) => api.readTargetFile(targetPath, file.path).then((found) => found.content)));
    return [view?.state.doc.toString() ?? "", ...texts];
  }

  let foundTable = $state<FoundTable | null>(null);
  let tableGrid = $state<TableGrid | null>(null);

  $effect(() => {
    if ($insertDialogStore !== "table-editor") {
      tableGrid = null;
      return;
    }
    foundTable = view ? findTableAt(view.state, view.state.selection.main.head, tableSyntax) : null;
    tableGrid = foundTable?.grid ?? emptyGrid(tableSyntax);
  });

  function saveTable(grid: TableGrid) {
    const code = buildTableCode(grid, foundTable);
    if (view && foundTable && foundTable.to <= view.state.doc.length) {
      view.dispatch({ changes: { from: foundTable.from, to: foundTable.to, insert: code } });
      view.focus();
      close();
      return;
    }
    insertAsBlock(grid.syntax === "typst" ? `#${code}` : code);
  }
</script>

{#if $insertDialogStore === "image"}
  <InsertImageModal source={imageSource} onInsert={insertAsBlock} onClose={close} />
{:else if $insertDialogStore === "table"}
  <InsertTableModal onInsert={insertAsBlock} onClose={close} />
{:else if $insertDialogStore === "table-editor" && tableGrid}
  <TableEditorModal grid={tableGrid} editing={foundTable !== null} onSave={saveTable} onClose={close} />
{:else if $insertDialogStore === "data-table" && app.target}
  <DataTableModal store={workspaceDataFiles(app.target)} syntax={tableSyntax} activePath={activePath ?? ""} onInsert={insertAsBlock} onClose={close} />
{:else if $insertDialogStore === "figure-grid"}
  <FigureGridModal source={gridImageSource(targetPath, tableSyntax)} syntax={tableSyntax} documentText={view?.state.doc.toString() ?? ""} onInsert={insertAsBlock} onClose={close} />
{:else if $insertDialogStore === "notation"}
  <NotationModal loadTexts={mathTexts} syntax={tableSyntax} onInsert={insertAsBlock} onClose={close} />
{:else if $insertDialogStore === "document"}
  <InsertDocumentModal {targetPath} {files} {activePath} onInsert={insertAsBlock} onClose={close} />
{:else if $insertDialogStore === "symbol"}
  <CharacterPickerModal title="Insert symbol" icon="mdi:omega" categories={symbolCategories} onPick={pickCharacter} onClose={close} />
{:else if $insertDialogStore === "emoji"}
  <CharacterPickerModal title="Insert emoji" icon="ph:smiley" categories={emojiCategories} onPick={pickCharacter} onClose={close} />
{/if}
