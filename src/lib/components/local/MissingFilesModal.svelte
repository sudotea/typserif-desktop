<script lang="ts">
  import { onMount } from "svelte";
  import Modal from "../Modal.svelte";
  import { answerMissingItems, mirrorStatus, runMirrorNow, type MissingAnswer, type MissingItem } from "#lib/ts/mirror";
  import { displayPath, refreshEntries, setError } from "#lib/ts/state.svelte";

  interface Props {
    onclose: () => void;
  }

  let { onclose }: Props = $props();

  const RENAMED_PREFIX = "renamed:";

  let items = $state<MissingItem[]>([]);
  let choices = $state<Record<string, string>>({});
  let loading = $state(true);
  let busy = $state(false);

  const itemKey = (item: MissingItem) => `${item.space}/${item.kind}/${item.cloud_id}`;
  const answered = $derived(items.filter((item) => choices[itemKey(item)]));

  function toAnswer(item: MissingItem): MissingAnswer {
    const choice = choices[itemKey(item)];
    const { space, kind, cloud_id } = item;
    if (choice.startsWith(RENAMED_PREFIX)) {
      return { space, kind, cloud_id, action: "renamed", new_path: choice.slice(RENAMED_PREFIX.length) };
    }
    return { space, kind, cloud_id, action: choice === "trash" ? "trash" : "restore", new_path: null };
  }

  function chooseForAll(choice: "trash" | "restore") {
    for (const item of items) choices[itemKey(item)] = choice;
  }

  async function apply() {
    busy = true;
    try {
      await answerMissingItems(answered.map(toAnswer));
      await runMirrorNow();
      await refreshEntries();
      onclose();
    } catch (error) {
      setError(error);
    } finally {
      busy = false;
    }
  }

  onMount(async () => {
    try {
      items = (await mirrorStatus()).last_report?.missing ?? [];
    } catch (error) {
      setError(error);
    }
    loading = false;
  });
</script>

<Modal title="Missing files" icon="ph:question" width="max-w-2xl" {onclose}>
  {#if !loading && items.length === 0}
    <p class="text-[13px] text-[var(--color-ink-muted)]">Nothing is missing from the sync folders.</p>
  {:else if items.length > 0}
    <p class="text-[13px] leading-relaxed text-[var(--color-ink-muted)]">
      These items are on the web but no longer in the sync folders. Choose what happened to each one. Items without an answer stay as they are, and new files of the same kind are not uploaded until then.
    </p>
    <div class="mt-3 flex gap-2">
      <button class="btn btn-secondary" disabled={busy} onclick={() => chooseForAll("restore")}>Restore all</button>
      <button class="btn btn-secondary" disabled={busy} onclick={() => chooseForAll("trash")}>Move all to trash</button>
    </div>
    <ul class="mt-3 flex flex-col gap-3">
      {#each items as item (itemKey(item))}
        <li class="flex flex-col gap-1.5">
          <span class="break-all text-[13px] font-medium">
            {displayPath(item.path)}
            {#if item.kind === "folder"}
              <span class="font-normal text-[var(--color-ink-muted)]">({item.items} {item.items === 1 ? "item" : "items"} inside)</span>
            {/if}
          </span>
          <select class="field text-sm" aria-label="What happened to {displayPath(item.path)}" disabled={busy} bind:value={choices[itemKey(item)]}>
            <option value={undefined}>Decide later</option>
            <option value="restore">Restore the local copy</option>
            <option value="trash">Move to the trash on the web</option>
            {#each item.candidates as candidate (candidate)}
              <option value={`${RENAMED_PREFIX}${candidate}`}>It was renamed to {displayPath(candidate)}</option>
            {/each}
          </select>
        </li>
      {/each}
    </ul>
  {/if}

  {#snippet footer()}
    <button class="btn btn-ghost" disabled={busy} onclick={onclose}>Cancel</button>
    <button class="btn btn-primary" disabled={busy || answered.length === 0} onclick={apply}>{busy ? "Applying..." : "Apply"}</button>
  {/snippet}
</Modal>
