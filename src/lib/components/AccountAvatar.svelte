<script lang="ts">
  import ProfilePicture from "./ProfilePicture.svelte";
  import { avatarFor } from "#lib/ts/review/client";
  import { app } from "#lib/ts/state.svelte";

  let { sizeClass = "h-7 w-7 text-xs" }: { sizeClass?: string } = $props();

  let avatarSource = $state<string | null>(null);

  const userId = $derived(app.account?.user_id ?? null);

  $effect(() => {
    const currentUserId = userId;
    avatarSource = null;
    if (!currentUserId) return;
    avatarFor(currentUserId).then((source) => {
      if (userId === currentUserId) avatarSource = source;
    });
  });
</script>

<ProfilePicture source={avatarSource} name={app.account?.username ?? ""} {sizeClass} />
