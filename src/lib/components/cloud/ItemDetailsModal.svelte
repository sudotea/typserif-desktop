<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "#lib/ts/api";
  import { fetchItemDetails, type CloudItem, type ItemAccess, type ItemDetails } from "#lib/ts/cloud-items";
  import { formatSize } from "#lib/ts/file-size";
  import { parseTimestamp } from "#lib/ts/view-filters";
  import Modal from "../Modal.svelte";
  import PersonRow from "../sharing/PersonRow.svelte";

  let { item, onclose }: { item: CloudItem; onclose: () => void } = $props();

  const accessSources: Record<ItemAccess["source"], string> = {
    owner: "Owner",
    team: "Team member",
    shared: "Shared directly",
    folder: "From folder",
  };
  const linkVerbs: Record<string, string> = { editor: "edit", suggester: "suggest changes", viewer: "view" };

  let details = $state<ItemDetails | null>(null);
  let problem = $state("");

  const rows = $derived(details ? describe(details) : []);

  function formatTime(value: string) {
    const time = parseTimestamp(value);
    return time ? new Date(time).toLocaleString() : value;
  }

  function describeLocation({ location, owner }: ItemDetails) {
    if (location === null) return "Shared with you";
    return [owner.is_team ? owner.name : "Home", ...location].join(" / ");
  }

  function describe(found: ItemDetails) {
    const lines: { label: string; value: string }[] = [
      { label: "Type", value: found.mime_type ? `${found.kind} (${found.mime_type})` : found.kind },
      { label: "Owner", value: found.owner.is_team ? `${found.owner.name} (team)` : found.owner.name },
      { label: found.kind === "folder" ? "Total size" : "Storage used", value: formatSize(found.size_bytes) },
      { label: "Your access", value: found.your_role },
      { label: "Location", value: describeLocation(found) },
      { label: "Created", value: formatTime(found.created_at) },
    ];
    if (found.updated_at) lines.push({ label: "Last modified", value: formatTime(found.updated_at) });
    if (found.kind !== "folder") lines.push({ label: "Last edited by", value: found.last_edited_by?.name ?? "Not recorded yet" });
    if (found.link_access) lines.push({ label: "Link sharing", value: `Anyone with the link can ${linkVerbs[found.link_access] ?? "view"}` });
    return lines;
  }

  onMount(async () => {
    try {
      details = await fetchItemDetails(item);
    } catch (error) {
      problem = api.errorMessage(error);
    }
  });
</script>

<Modal title={details?.name ?? item.name} icon="ph:info" width="max-w-lg" {onclose}>
  {#if problem}
    <p class="text-xs text-[var(--color-danger)]">{problem}</p>
  {:else if !details}
    <p class="text-xs text-[var(--color-ink-muted)]">Loading...</p>
  {:else}
    <dl class="grid grid-cols-2 gap-4">
      {#each rows as row (row.label)}
        <div class="min-w-0">
          <dt class="text-xs text-[var(--color-ink-muted)]">{row.label}</dt>
          <dd class="break-words text-sm">{row.value}</dd>
        </div>
      {/each}
    </dl>
    {#if details.access.length > 0}
      <h3 class="section-label pb-1 pt-5">Who has access</h3>
      {#each details.access as person, index (index)}
        <PersonRow name={person.name} email={person.email}>
          <span class="text-right text-xs text-[var(--color-ink-muted)]">
            <span class="block capitalize">{person.role}</span>
            {#if person.source !== "owner"}{accessSources[person.source]}{person.via ? ` "${person.via}"` : ""}{/if}
          </span>
        </PersonRow>
      {/each}
    {/if}
  {/if}

  {#snippet footer()}
    <button class="btn btn-primary" onclick={onclose}>Done</button>
  {/snippet}
</Modal>
