<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "#lib/ts/api";
  import { activeCloudSpace } from "#lib/ts/cloud-spaces";
  import { fetchPublicLinks, linksAllowed, removePublicLink, renamePublicLink, type OwnPublicLinks, type PublicLink } from "#lib/ts/public-links";
  import { app } from "#lib/ts/state.svelte";
  import PromptModal from "../PromptModal.svelte";
  import PublicLinkRow from "./PublicLinkRow.svelte";
  import SettingsCard from "./SettingsCard.svelte";
  import SettingsHeader from "./SettingsHeader.svelte";
  import SignInNotice from "./SignInNotice.svelte";

  let { onsignin }: { onsignin: () => void } = $props();

  let owned = $state<OwnPublicLinks | null>(null);
  let renaming = $state<PublicLink | null>(null);
  let busy = $state(false);
  let problem = $state("");

  const allowed = $derived(owned !== null && linksAllowed(owned.policy));
  const team = $derived(activeCloudSpace());

  async function run(action: () => Promise<void>) {
    busy = true;
    problem = "";
    try {
      await action();
    } catch (error) {
      problem = api.errorMessage(error);
    }
    busy = false;
  }

  const load = () =>
    run(async () => {
      owned = await fetchPublicLinks();
    });

  const remove = (link: PublicLink) =>
    run(async () => {
      await removePublicLink(link);
      if (owned) owned.links = owned.links.filter((other) => other.id !== link.id);
    });

  function rename(link: PublicLink, name: string) {
    renaming = null;
    return run(async () => {
      const renamed = await renamePublicLink(link, name);
      if (owned) owned.links = owned.links.map((other) => (other.id === renamed.id ? renamed : other));
    });
  }

  onMount(() => {
    if (app.account) load();
  });
</script>

<SettingsHeader
  title="Public links"
  description="Public addresses that always show the latest version of a document or project. Create them from the Share window on the web."
  icon="ph:globe"
/>

{#if !app.account}
  <SignInNotice message="Sign in to Typserif to see your public links." {onsignin} />
{:else}
  {#if problem}<p class="mb-3 text-xs text-[var(--color-danger)]">{problem}</p>{/if}
  {#if owned && !allowed}
    <p class="mb-3 text-xs text-[var(--color-warning)]">An administrator has turned off public links. Your links do not work until they are turned back on.</p>
  {/if}
  {#if owned}
    <SettingsCard title={team ? `Links of ${team.name}` : "Your links"}>
      {#each owned.links as link (link.id)}
        <PublicLinkRow {link} {busy} onrename={allowed ? () => (renaming = link) : undefined} onremove={() => remove(link)} />
      {:else}
        <p class="px-4 py-3 text-xs text-[var(--color-ink-muted)]">There are no public links.</p>
      {/each}
    </SettingsCard>
  {:else if !problem}
    <p class="text-xs text-[var(--color-ink-muted)]">Loading...</p>
  {/if}
{/if}

{#if renaming}
  {const link = $derived(renaming)}
  <PromptModal
    title="Rename public link"
    label="Link name"
    icon="ph:globe"
    value={link.slug}
    confirmLabel="Rename"
    onsubmit={(name) => rename(link, name)}
    onclose={() => (renaming = null)}
  />
{/if}
