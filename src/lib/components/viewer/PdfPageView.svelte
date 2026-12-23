<script lang="ts">
  import Icon from "@iconify/svelte";
  import { onMount } from "svelte";
  import PdfEditor from "#lib/components/pdf-editor/PdfEditor.svelte";
  import { closePdfPage, type OpenPdf } from "#lib/ts/pdf-page.svelte";
  import { saveExportedFile } from "#lib/ts/pdf-storages";
  import { setError } from "#lib/ts/state.svelte";

  let { pdf }: { pdf: OpenPdf } = $props();

  async function closeSession({ name, session }: OpenPdf) {
    await session.close();
    if (session.hasUnsavedChanges) setError(`Your latest changes to ${name} were not saved. ${session.saveProblem}`);
  }

  onMount(() => {
    const opened = pdf;
    void opened.session.open();
    return () => void closeSession(opened);
  });
</script>

{#snippet backButton()}
  <button class="btn btn-ghost px-2" onclick={closePdfPage}>
    <Icon icon="ph:arrow-left" />
    {pdf.origin === "cloud" ? "Cloud" : "Files"}
  </button>
{/snippet}

<div class="min-w-0 flex-1">
  <PdfEditor session={pdf.session} name={pdf.name} wantsToEdit={pdf.canEdit} before={backButton} onexport={saveExportedFile} />
</div>
