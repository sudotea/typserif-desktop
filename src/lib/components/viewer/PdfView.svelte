<script lang="ts">
  import { onMount, untrack, type Snippet } from "svelte";
  import PdfEditor from "#lib/components/pdf-editor/PdfEditor.svelte";
  import { PdfSession } from "#lib/ts/pdf-editor/pdf-session.svelte";
  import { app, setError } from "#lib/ts/state.svelte";
  import { saveExportedFile, workspacePdfStorage } from "#lib/ts/pdf-storages";

  interface Props {
    path: string;
    actions?: Snippet;
  }

  let { path, actions }: Props = $props();

  const session = untrack(() => new PdfSession({ storage: workspacePdfStorage(path), author: app.account?.username ?? "", canEdit: true }));
  const name = $derived(path.split("/").pop() ?? path);

  async function closeSession() {
    await session.close();
    if (session.hasUnsavedChanges) setError(`Your latest changes to ${name} were not saved. ${session.saveProblem}`);
  }

  onMount(() => {
    void session.open();
    return () => void closeSession();
  });
</script>

<PdfEditor {session} {name} wantsToEdit {actions} onexport={saveExportedFile} />
