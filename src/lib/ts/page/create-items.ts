import type { CreateOption } from "#lib/ts/menu-actions";
import type { DocumentLanguage } from "#lib/ts/document-language";
import { confirmServerHas, setError } from "#lib/ts/state.svelte";
import { dialogs, type Dialog } from "./dialogs.svelte";
import { uploadCloudFiles } from "./cloud-actions";
import { convertCloudDocuments, importCloudZip, openTemplates } from "./cloud-imports";
import { convertDocuments, importZip } from "./entry-actions";
import { importFiles } from "./target-actions";

function openDialog(dialog: Dialog, language: DocumentLanguage = "typst") {
  dialogs.createLanguage = language;
  dialogs.current = dialog;
}

const documentItem = (kind: "new-document" | "new-cloud-document"): CreateOption => ({
  label: "Document",
  description: "A Typst or LaTeX document",
  icon: "mdi:file-document-outline",
  color: "text-[var(--color-accent)]",
  run: () => openDialog({ kind }),
});

const latexItem = (kind: "new-document" | "new-cloud-document"): CreateOption => ({
  label: "LaTeX document",
  description: "LaTeX compiled with Tectonic",
  icon: "mdi:sigma",
  color: "text-teal-500",
  run: () => openDialog({ kind }, "latex"),
});

const projectItem = (kind: "new-project" | "new-cloud-project"): CreateOption => ({
  label: "Project",
  description: "Multi-file workspace",
  icon: "mdi:folder-star",
  color: "text-indigo-500",
  run: () => openDialog({ kind }),
});

async function openCloudDrawingDialog() {
  if (await confirmServerHas("drawings")) openDialog({ kind: "new-drawing", cloud: true });
  else setError("Could not confirm that your Typserif server supports drawings. Check the connection or update the server.");
}

const drawingItem = (cloud: boolean): CreateOption => ({
  label: "Drawing",
  description: "Excalidraw sketch",
  icon: "mdi:draw",
  color: "text-orange-500",
  run: () => (cloud ? openCloudDrawingDialog() : openDialog({ kind: "new-drawing", cloud })),
});

const folderItem = (kind: "new-folder" | "new-cloud-folder"): CreateOption => ({
  label: "Folder",
  description: "Organize your files",
  icon: "mdi:folder-plus",
  color: "text-yellow-500",
  run: () => openDialog({ kind }),
});

const markdownItem = (cloud: boolean): CreateOption => ({
  label: "Markdown file",
  description: "Notes or a README with a live preview",
  icon: "mdi:language-markdown",
  color: "text-emerald-500",
  run: () => openDialog({ kind: "new-markdown", cloud }),
});

const templateItem = (destination: "local" | "cloud"): CreateOption => ({
  label: "From template",
  description: "Start from a Typst Universe template",
  icon: "mdi:view-grid-plus-outline",
  color: "text-sky-500",
  run: () => openTemplates(destination),
});

export function localCreateItems(): CreateOption[] {
  return [
    documentItem("new-document"),
    latexItem("new-document"),
    projectItem("new-project"),
    drawingItem(false),
    markdownItem(false),
    templateItem("local"),
    folderItem("new-folder"),
  ];
}

interface ImportActions {
  cloud: boolean;
  files: () => void;
  convert: () => void;
  zip: () => void;
}

function importItems({ cloud, files, convert, zip }: ImportActions): CreateOption[] {
  return [
    { label: "Files", description: "PDF, CSV, Excel, LaTeX, images and any other", icon: "mdi:file-upload-outline", color: "text-emerald-500", run: files },
    { label: "Convert to Typst", description: ".docx, .tex, .md, .html", icon: "mdi:file-import", color: "text-purple-500", run: convert },
    {
      label: "Word, Google Docs or Notion",
      description: "as a project with pictures",
      icon: "mdi:file-word-outline",
      color: "text-blue-500",
      run: () => openDialog({ kind: "import-document", cloud }),
    },
    { label: "ZIP archive", description: "as a project", icon: "mdi:folder-zip-outline", color: "text-amber-500", run: zip },
    { label: "Git repository", description: "GitHub, GitLab, Git", icon: "mdi:git", color: "text-orange-500", run: () => openDialog({ kind: "import-git", cloud }) },
  ];
}

export function localImportItems() {
  return importItems({ cloud: false, files: () => importFiles(), convert: convertDocuments, zip: importZip });
}

export function cloudImportItems() {
  return importItems({ cloud: true, files: uploadCloudFiles, convert: convertCloudDocuments, zip: importCloudZip });
}

export function cloudCreateItems(): CreateOption[] {
  return [
    documentItem("new-cloud-document"),
    latexItem("new-cloud-document"),
    projectItem("new-cloud-project"),
    drawingItem(true),
    markdownItem(true),
    templateItem("cloud"),
    folderItem("new-cloud-folder"),
  ];
}
