<script lang="ts">
  import Icon from "@iconify/svelte";
  import { onMount, untrack } from "svelte";
  import { mirrorStatus, onMirrorFinished } from "#lib/ts/mirror";
  import { dialogs } from "#lib/ts/page/dialogs.svelte";
  import { app } from "#lib/ts/state.svelte";

  let missingCount = $state(0);

  function countMissing() {
    mirrorStatus().then(
      (status) => (missingCount = status.last_report?.missing.length ?? 0),
      () => {},
    );
  }

  $effect(() => {
    void app.account;
    untrack(countMissing);
  });

  onMount(() => {
    const stop = onMirrorFinished(countMissing);
    return () => {
      stop.then((unlisten) => unlisten());
    };
  });
</script>

{#if missingCount > 0 && app.account}
  <div class="flex shrink-0 items-center gap-3 border-b border-[var(--color-line)] bg-[var(--color-surface)] px-4 py-2 text-xs" role="status">
    <Icon icon="ph:question" class="shrink-0 text-base text-[var(--color-accent)]" />
    <span class="min-w-0 flex-1">
      {missingCount === 1 ? "An item is" : `${missingCount} items are`} missing from the Sync folder. Nothing changes on the web until you choose what happened.
    </span>
    <button class="btn btn-secondary h-7" onclick={() => (dialogs.current = { kind: "missing-files" })}>Review</button>
  </div>
{/if}
