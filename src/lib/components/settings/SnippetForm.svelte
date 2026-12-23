<script lang="ts">
  import { untrack } from "svelte";
  import * as api from "#lib/ts/api";
  import type { SnippetDraft } from "#lib/ts/editor/snippets";
  import Modal from "../Modal.svelte";

  interface Props {
    initialDraft: SnippetDraft;
    owners: { id: string; label: string }[];
    editing: boolean;
    onsave: (draft: SnippetDraft) => Promise<void>;
    onclose: () => void;
  }

  let { initialDraft, owners, editing, onsave, onclose }: Props = $props();

  const EXAMPLE = "#block(stroke: 1pt, inset: 8pt)[\n  *Theorem.* $1\n]";

  let draft = $state(untrack(() => ({ ...initialDraft })));
  let saving = $state(false);
  let problem = $state("");

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    saving = true;
    problem = "";
    try {
      await onsave({ ...draft, shortcut: draft.shortcut.trim().toLowerCase() });
    } catch (error) {
      problem = api.errorMessage(error);
    }
    saving = false;
  }
</script>

<Modal title={editing ? "Edit snippet" : "New snippet"} icon="ph:text-aa" width="max-w-xl" {onclose}>
  <form id="snippet-form" class="flex flex-col gap-3 text-xs" onsubmit={submit}>
    <label class="flex flex-col gap-1">
      Name
      <input class="field" bind:value={draft.name} required maxlength="60" placeholder="Theorem box" />
    </label>
    <div class="flex flex-wrap gap-3">
      <label class="flex min-w-32 flex-1 flex-col gap-1">
        Shortcut
        <input class="field" bind:value={draft.shortcut} required maxlength="30" pattern="[A-Za-z0-9_\-]+" placeholder="thm" />
      </label>
      <label class="flex flex-col gap-1">
        Files
        <select class="field w-auto" bind:value={draft.language}>
          <option value="any">All files</option>
          <option value="typst">Typst</option>
          <option value="latex">LaTeX</option>
        </select>
      </label>
      {#if owners.length > 1}
        <label class="flex flex-col gap-1">
          Belongs to
          <select class="field w-auto" bind:value={draft.account_id} disabled={editing}>
            {#each owners as owner (owner.id)}<option value={owner.id}>{owner.label}</option>{/each}
          </select>
        </label>
      {/if}
    </div>
    <label class="flex flex-col gap-1">
      Text
      <textarea class="field resize-y font-mono" bind:value={draft.body} required rows="8" spellcheck="false" placeholder={EXAMPLE}></textarea>
    </label>
    <p class="text-[var(--color-ink-muted)]">Write <code>$1</code>, <code>$2</code> and so on where the cursor should stop. Press Tab to go to the next one.</p>
    {#if problem}<p class="text-[var(--color-danger)]">{problem}</p>{/if}
  </form>

  {#snippet footer()}
    <button class="btn btn-ghost" onclick={onclose}>Cancel</button>
    <button type="submit" form="snippet-form" class="btn btn-primary" disabled={saving}>Save</button>
  {/snippet}
</Modal>
