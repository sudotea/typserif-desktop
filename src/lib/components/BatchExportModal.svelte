<script lang="ts">
  import Icon from "@iconify/svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import Modal from "#lib/components/Modal.svelte";
  import * as api from "#lib/ts/api";
  import { batchFileNames, readBatchTable, type BatchTable } from "#lib/ts/batch-rows";
  import { loadInParallel } from "#lib/ts/load-in-parallel";
  import { app, saveActiveFile, setStatus } from "#lib/ts/state.svelte";

  let { onclose }: { onclose: () => void } = $props();

  const SHOWN_NAMES = 5;
  const PARALLEL_EXPORTS = 4;

  const target = app.target?.path ?? "";
  const entrypoint = app.activePath && /\.typ$/i.test(app.activePath) ? app.activePath : (app.target?.entrypoint ?? "");
  const isTypst = /\.typ$/i.test(entrypoint);
  const projectTables = (app.target?.files ?? []).filter((file) => /\.csv$/i.test(file.path)).map((file) => file.path);

  let table = $state.raw<BatchTable | null>(null);
  let sourceName = $state("");
  let pattern = $state("");
  let folder = $state("");
  let exported = $state(0);
  let failures = $state<string[]>([]);
  let phase = $state<"setup" | "running" | "finished">("setup");
  let stopped = false;
  let problem = $state("");

  let names = $derived(table ? batchFileNames(pattern, table.rows) : []);
  let example = $derived(table?.columns[0] ?? "name");

  function useTable(name: string, text: string) {
    const found = readBatchTable(text);
    problem = found.rows.length === 0 ? "This file needs a header row and at least one row of values." : "";
    table = found.rows.length === 0 ? null : found;
    sourceName = name;
    pattern = `{${found.columns[0] ?? "number"}}`;
  }

  async function chooseProjectTable(path: string) {
    try {
      const file = await api.readTargetFile(target, path);
      useTable(path, file.content);
    } catch (error) {
      problem = api.errorMessage(error);
    }
  }

  async function chooseDeviceTable(event: Event & { currentTarget: HTMLInputElement }) {
    const file = event.currentTarget.files?.[0];
    if (file) useTable(file.name, await file.text());
  }

  async function chooseFolder() {
    const chosen = await open({ directory: true, multiple: false, title: "Choose where to save the PDFs" });
    if (chosen) folder = chosen;
  }

  async function run() {
    if (!table || !folder) return;
    problem = "";
    if (app.dirty) await saveActiveFile();
    if (app.dirty) {
      problem = "The open file could not be saved, so nothing was exported.";
      return;
    }
    phase = "running";
    exported = 0;
    failures = [];
    stopped = false;
    const jobs = table.rows.map((values, index) => ({ values, fileName: names[index] }));
    await loadInParallel(
      jobs,
      () => !stopped,
      async ({ values, fileName }) => {
        try {
          await api.exportBatchRow(target, { entrypoint, values, folder, fileName });
          exported += 1;
        } catch (error) {
          failures.push(`${fileName}: ${api.errorMessage(error)}`);
        }
      },
      PARALLEL_EXPORTS,
    );
    phase = "finished";
    setStatus(`Exported ${exported} of ${jobs.length} PDFs to ${folder}`);
  }

  function closeDialog() {
    stopped = true;
    onclose();
  }
</script>

<Modal title="One PDF per CSV row" icon="ph:stack" width="max-w-xl" onclose={closeDialog}>
  {#if !isTypst}
    <p class="text-sm text-[var(--color-ink-muted)]">Batch export works with Typst files. Open the .typ file to use as the template first.</p>
  {:else if phase === "setup"}
    <div class="flex flex-col gap-4 text-sm">
      <p class="text-xs text-[var(--color-ink-muted)]">
        {entrypoint} is compiled once for each row. Read a value from the row with
        <code class="rounded bg-[var(--color-surface-sunken)] px-1">{`#sys.inputs.at("${example}", default: "Example")`}</code>
      </p>

      <div class="flex flex-wrap items-center gap-2">
        {#if projectTables.length > 0}
          <select class="field w-auto" aria-label="CSV file in this project" value="" onchange={(event) => event.currentTarget.value && chooseProjectTable(event.currentTarget.value)}>
            <option value="">CSV file in this project</option>
            {#each projectTables as path (path)}<option value={path}>{path}</option>{/each}
          </select>
        {/if}
        <label class="btn btn-secondary cursor-pointer">
          <Icon icon="ph:file-csv" /> From this device
          <input type="file" accept=".csv,.tsv,.txt" class="sr-only" onchange={chooseDeviceTable} />
        </label>
        {#if table}<span class="text-xs text-[var(--color-ink-muted)]">{sourceName}: {table.rows.length} {table.rows.length === 1 ? "row" : "rows"}</span>{/if}
      </div>

      {#if table}
        <div>
          <label class="section-label mb-1 block" for="batch-pattern">File names</label>
          <input id="batch-pattern" bind:value={pattern} class="field" />
          <div class="mt-1.5 flex flex-wrap gap-1">
            {#each new Set([...table.columns, "number"]) as column (column)}
              <button type="button" class="chip bg-[var(--color-surface-sunken)] text-[var(--color-ink-muted)]" onclick={() => (pattern += `{${column}}`)}>{column}</button>
            {/each}
          </div>
          <ul class="mt-2 text-xs text-[var(--color-ink-muted)]">
            {#each names.slice(0, SHOWN_NAMES) as name (name)}<li class="truncate">{name}.pdf</li>{/each}
            {#if names.length > SHOWN_NAMES}<li>and {names.length - SHOWN_NAMES} more</li>{/if}
          </ul>
        </div>
        <div class="flex items-center gap-2">
          <button type="button" class="btn btn-secondary" onclick={chooseFolder}><Icon icon="ph:folder-open" /> Choose folder</button>
          <span class="min-w-0 flex-1 truncate text-xs text-[var(--color-ink-muted)]" title={folder}>{folder || "No folder chosen"}</span>
        </div>
        <p class="text-xs text-[var(--color-ink-muted)]">PDFs with the same names in that folder are replaced.</p>
      {/if}
    </div>
  {:else}
    <div class="flex flex-col gap-3 text-sm">
      <p role="status">{exported + failures.length} of {names.length} done{failures.length > 0 ? `, ${failures.length} failed` : ""}</p>
      <progress class="w-full" max={names.length} value={exported + failures.length}></progress>
      {#if failures.length > 0}
        <ul class="scroll-thin max-h-48 overflow-y-auto text-xs text-[var(--color-danger)]">
          {#each failures as failure (failure)}<li class="py-0.5">{failure}</li>{/each}
        </ul>
      {/if}
    </div>
  {/if}
  {#if problem}<p role="alert" class="mt-3 text-sm text-[var(--color-danger)]">{problem}</p>{/if}

  {#snippet footer()}
    {#if phase === "running"}
      <button class="btn btn-secondary" onclick={() => (stopped = true)}>Stop</button>
    {:else if phase === "finished"}
      <button class="btn btn-secondary" onclick={() => (phase = "setup")}>Back</button>
      <button class="btn btn-primary" onclick={closeDialog}>Done</button>
    {:else}
      <button class="btn btn-secondary" onclick={closeDialog}>Cancel</button>
      <button class="btn btn-primary" disabled={!isTypst || !table || !folder} onclick={run}>Export {names.length || ""} PDFs</button>
    {/if}
  {/snippet}
</Modal>
