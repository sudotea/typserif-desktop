<script lang="ts">
  import Icon from "@iconify/svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { onMount } from "svelte";
  import AppLogo from "../AppLogo.svelte";
  import SettingsCard from "./SettingsCard.svelte";
  import SettingsHeader from "./SettingsHeader.svelte";
  import * as api from "#lib/ts/api";
  import type { AppInfo } from "#lib/ts/api";

  let { serverVersion }: { serverVersion: string } = $props();

  let info = $state<AppInfo | null>(null);

  onMount(() => {
    api.appInfo().then(
      (result) => (info = result),
      () => (info = null),
    );
  });

  const links = [
    {
      label: "Typst Documentation",
      url: "https://typst.app/docs/",
      icon: "ph:book-open",
    },
    {
      label: "Typst Universe",
      url: "https://typst.app/universe/",
      icon: "ph:planet",
    },
    {
      label: "GitHub Repository",
      url: "https://github.com/sudotea/typserif-desktop.git",
      icon: "ph:github-logo",
    },
    {
      label: "Report an Issue",
      url: "https://github.com/sudotea/typserif-desktop/issues",
      icon: "ph:bug",
    },
  ];
</script>

<SettingsHeader title="About" description="Version information and links." icon="ph:info" />
<div class="flex flex-col gap-4">
  <SettingsCard>
    <div class="flex items-center gap-3 px-4 py-3">
      <AppLogo sizeClass="h-11 w-11" />
      <div>
        <p class="text-sm font-semibold">Typserif Desktop</p>
        <p class="text-xs text-[var(--color-ink-muted)]">A local editor for Typst documents</p>
      </div>
    </div>
    {#if info}
      {#each [["Version", info.version], ["Server version", serverVersion], ["Typst", info.typst_version], ["Tauri", info.tauri_version], ["Author", info.authors], ["License", info.license]] as [label, value]}
        <div class="flex justify-between px-4 py-2 text-xs">
          <span class="text-[var(--color-ink-muted)]">{label}</span>
          <span class="font-medium">{value}</span>
        </div>
      {/each}
    {/if}
  </SettingsCard>

  <SettingsCard title="Links">
    {#each links as link}
      <button class="flex w-full items-center gap-2 px-4 py-2.5 text-xs transition hover:bg-[var(--color-surface-sunken)]/60" onclick={() => openUrl(link.url)}>
        <Icon icon={link.icon} class="text-base text-[var(--color-accent)]" />
        <span class="flex-1 text-left">{link.label}</span>
        <Icon icon="ph:arrow-square-out" class="text-[var(--color-ink-muted)]" />
      </button>
    {/each}
  </SettingsCard>

  <p class="text-[11px] leading-relaxed text-[var(--color-ink-muted)]">
    Typserif Desktop is a community application and is not affiliated with, endorsed by, or supported by the
    official Typst project. The links above open the official Typst website in your browser.
  </p>
</div>
