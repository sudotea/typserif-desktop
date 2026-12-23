<script lang="ts">
  import ProfilePicture from "./ProfilePicture.svelte";
  import { savedAccountAvatar } from "#lib/ts/account";
  import type { SavedAccount } from "#lib/ts/api";

  let { account, sizeClass }: { account: SavedAccount; sizeClass?: string } = $props();

  let source = $state<string | null>(null);

  $effect(() => {
    let cancelled = false;
    source = null;
    savedAccountAvatar(account.key).then((loaded) => {
      if (!cancelled) source = loaded;
    });
    return () => {
      cancelled = true;
    };
  });
</script>

<ProfilePicture {source} name={account.username || account.email} {sizeClass} />
