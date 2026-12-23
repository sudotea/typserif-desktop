<script lang="ts">
  import { formatShortDate } from "#lib/ts/cloud-entries";
  import { formatSize } from "#lib/ts/file-size";
  import type { TeamDetail } from "#lib/ts/teams";

  let { team }: { team: TeamDetail } = $props();

  const storage = $derived.by(() => {
    const used = formatSize(team.overview.usage.total_size_bytes);
    return team.overview.quota_bytes > 0 ? `${used} of ${formatSize(team.overview.quota_bytes)}` : used;
  });
  const rows = $derived([
    ["Storage used", storage],
    ["Documents", team.overview.documents],
    ["Projects", team.overview.projects],
    ["Files", team.overview.files],
    ["Packages", team.overview.packages],
    ["Created", formatShortDate(team.created_at)],
  ]);
</script>

<section class="border-t border-[var(--color-line)] pt-4">
  <h3 class="section-label pb-1">Overview</h3>
  {#each rows as [label, value] (label)}
    <div class="flex justify-between py-1 text-xs">
      <span class="text-[var(--color-ink-muted)]">{label}</span>
      <span class="font-medium tabular-nums">{value}</span>
    </div>
  {/each}
</section>
