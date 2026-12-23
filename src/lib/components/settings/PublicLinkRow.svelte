<script lang="ts">
  import Icon from "@iconify/svelte";
  import { writeText } from "@tauri-apps/plugin-clipboard-manager";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { formatShortDate } from "#lib/ts/cloud-entries";
  import { lastOpened, linkFormats, publicUrl, type LinkFormat, type PublicLink } from "#lib/ts/public-links";
  import { app, setError } from "#lib/ts/state.svelte";

  interface Props {
    link: PublicLink;
    busy: boolean;
    onrename?: () => void;
    onremove: () => void;
  }

  let { link, busy, onrename, onremove }: Props = $props();

  let copied = $state<LinkFormat | null>(null);
  let confirming = $state(false);

  const formats = $derived(linkFormats.filter(({ format }) => link[format].enabled));
  const opened = $derived(lastOpened(link));

  const urlOf = (format: LinkFormat) => publicUrl(app.settings?.server_url ?? "", link, format);

  async function copy(format: LinkFormat) {
    try {
      await writeText(urlOf(format));
      copied = format;
      setTimeout(() => (copied = null), 1500);
    } catch (error) {
      setError(error);
    }
  }
</script>

<div class="flex items-center gap-3 px-4 py-3 text-xs">
  <div class="min-w-0 flex-1">
    <p class="truncate text-[13px] font-medium">{link.item_name || "Untitled"}</p>
    <p class="truncate text-[var(--color-ink-muted)]">
      <code>{link.slug}</code> · {opened ? `Last opened ${formatShortDate(opened)}` : `Created ${formatShortDate(link.created_at)}`}
    </p>
    <div class="mt-1.5 flex flex-wrap gap-1.5">
      {#each formats as { format, label, icon } (format)}
        <span class="chip bg-[var(--color-surface-sunken)]">
          <button class="flex items-center gap-1 hover:text-[var(--color-accent)]" title="Open in the browser" onclick={() => openUrl(urlOf(format)).catch(setError)}>
            <Icon {icon} />{label}
          </button>
          <span class="text-[var(--color-ink-muted)]" title="Views">{link[format].views}</span>
          <button class="hover:text-[var(--color-accent)]" title="Copy link" aria-label="Copy {label} link" onclick={() => copy(format)}>
            <Icon icon={copied === format ? "ph:check" : "ph:copy"} />
          </button>
        </span>
      {/each}
    </div>
  </div>
  {#if confirming}
    <span class="text-[var(--color-ink-muted)]">Remove this link?</span>
    <button class="btn btn-ghost" onclick={() => (confirming = false)}>Cancel</button>
    <button class="btn btn-danger" disabled={busy} onclick={onremove}>Remove</button>
  {:else}
    {#if onrename}
      <button class="icon-btn" disabled={busy} title="Rename" aria-label="Rename {link.slug}" onclick={onrename}><Icon icon="ph:pencil-simple" /></button>
    {/if}
    <button class="icon-btn" disabled={busy} title="Remove" aria-label="Remove {link.slug}" onclick={() => (confirming = true)}><Icon icon="ph:trash" /></button>
  {/if}
</div>
