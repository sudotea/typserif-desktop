<script lang="ts">
  let { message, onsignin }: { message: string; onsignin: () => void } = $props();
</script>

<div class="card flex items-center gap-3 px-4 py-3">
  <p class="flex-1 text-xs text-[var(--color-ink-muted)]">{message}</p>
  <button class="btn btn-primary" onclick={onsignin}>Sign in</button>
</div>
