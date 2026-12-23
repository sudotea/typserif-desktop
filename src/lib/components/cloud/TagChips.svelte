<script lang="ts">
  import TagLabels from "../drive/TagLabels.svelte";
  import { itemKey, tagsByItem, type DriveCategory } from "#lib/ts/tags";

  let { kind, id, limit = Infinity }: { kind: DriveCategory; id: string; limit?: number } = $props();

  let tags = $derived($tagsByItem.get(itemKey(kind, id)) ?? []);
</script>

<TagLabels {tags} {limit} />
