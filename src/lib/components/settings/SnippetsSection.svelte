<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "@iconify/svelte";
  import * as api from "#lib/ts/api";
  import {
    createSnippet,
    deleteSnippet,
    loadSnippets,
    snippetsStore,
    updateSnippet,
    type Snippet,
    type SnippetDraft,
    type SnippetLanguage,
  } from "#lib/ts/editor/snippets";
  import { app } from "#lib/ts/state.svelte";
  import ConfirmModal from "../ConfirmModal.svelte";
  import SettingsCard from "./SettingsCard.svelte";
  import SettingsHeader from "./SettingsHeader.svelte";
  import SignInNotice from "./SignInNotice.svelte";
  import SnippetForm from "./SnippetForm.svelte";

  let { onsignin }: { onsignin: () => void } = $props();

  const languageLabels: Record<SnippetLanguage, string> = { any: "All files", typst: "Typst", latex: "LaTeX" };

  let form = $state<{ snippetId: string | null; draft: SnippetDraft } | null>(null);
  let removing = $state<Snippet | null>(null);
  let problem = $state("");

  const owners = $derived([
    { id: app.account?.user_id ?? "", label: "Only me" },
    ...app.cloudSpaces.filter((space) => space.role !== "viewer").map((space) => ({ id: space.id, label: space.name })),
  ]);
  const groups = $derived.by(() => {
    const byOwner = new Map<string, Snippet[]>();
    for (const entry of $snippetsStore) {
      const owner = entry.owner_name ?? "Your snippets";
      byOwner.set(owner, [...(byOwner.get(owner) ?? []), entry]);
    }
    return [...byOwner.entries()];
  });

  function startNew() {
    form = { snippetId: null, draft: { account_id: app.account?.user_id ?? "", name: "", shortcut: "", body: "", language: "any" } };
  }

  function startEditing({ id, account_id, name, shortcut, body, language }: Snippet) {
    form = { snippetId: id, draft: { account_id, name, shortcut, body, language } };
  }

  async function save(draft: SnippetDraft) {
    if (form?.snippetId) await updateSnippet(form.snippetId, draft);
    else await createSnippet(draft);
    form = null;
  }

  async function remove(entry: Snippet) {
    removing = null;
    problem = "";
    try {
      await deleteSnippet(entry.id);
    } catch (error) {
      problem = api.errorMessage(error);
    }
  }

  onMount(() => {
    if (app.account) loadSnippets(true);
  });
</script>

<SettingsHeader
  title="Snippets"
  description="Text you use often. Type / in the editor and pick one, or type its shortcut. Team snippets are shared with everyone in the team."
  icon="ph:text-aa"
/>

{#if !app.account}
  <SignInNotice message="Sign in to Typserif to use and edit your snippets." {onsignin} />
{:else}
  <div class="flex flex-col gap-4">
    <button class="btn btn-primary self-end" onclick={startNew}><Icon icon="ph:plus" />New snippet</button>
    {#if problem}<p class="text-xs text-[var(--color-danger)]">{problem}</p>{/if}
    {#each groups as [owner, entries] (owner)}
      <SettingsCard title={owner}>
        {#each entries as entry (entry.id)}
          <div class="flex items-center gap-2 px-4 py-2.5">
            <div class="min-w-0 flex-1">
              <p class="truncate text-[13px] font-medium">{entry.name}</p>
              <p class="truncate text-xs text-[var(--color-ink-muted)]"><code>{entry.shortcut}</code> · {languageLabels[entry.language]}</p>
            </div>
            {#if entry.can_edit}
              <button class="icon-btn" title="Edit" aria-label="Edit {entry.name}" onclick={() => startEditing(entry)}><Icon icon="ph:pencil-simple" /></button>
              <button class="icon-btn" title="Delete" aria-label="Delete {entry.name}" onclick={() => (removing = entry)}><Icon icon="ph:trash" /></button>
            {/if}
          </div>
        {/each}
      </SettingsCard>
    {:else}
      <p class="text-xs text-[var(--color-ink-muted)]">You have no snippets yet.</p>
    {/each}
  </div>
{/if}

{#if form}
  <SnippetForm initialDraft={form.draft} {owners} editing={form.snippetId !== null} onsave={save} onclose={() => (form = null)} />
{/if}

{#if removing}
  {const entry = $derived(removing)}
  <ConfirmModal title="Delete snippet" message={`Delete '${entry.name}'?`} onconfirm={() => remove(entry)} onclose={() => (removing = null)} />
{/if}
