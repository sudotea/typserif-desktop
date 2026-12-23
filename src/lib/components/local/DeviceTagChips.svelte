<script lang="ts">
  import TagLabels from "../drive/TagLabels.svelte";
  import { deviceTagsByPath } from "#lib/ts/device-tags";

  let { path, limit = Infinity }: { path: string; limit?: number } = $props();

  const tags = $derived($deviceTagsByPath.get(path) ?? []);
</script>

<TagLabels {tags} {limit} />
