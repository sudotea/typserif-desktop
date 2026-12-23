<script lang="ts">
  import type { Point } from "#lib/ts/selection/selection-box";

  let { pointer, label }: { pointer: Point; label: string } = $props();
</script>

<div
  aria-hidden="true"
  class="pointer-events-none fixed z-50 max-w-64 truncate rounded-lg border border-[var(--color-line)] bg-[var(--color-surface-raised)] px-3 py-1.5 text-xs font-medium text-[var(--color-ink)] shadow-xl"
  style="left: {pointer.x + 12}px; top: {pointer.y + 12}px;"
>
  {label}
</div>
