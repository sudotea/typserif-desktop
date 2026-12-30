import * as api from "#lib/ts/api";
import { canChangeActiveSpace } from "#lib/ts/cloud-spaces";
import type { DocumentLanguage } from "#lib/ts/document-language";
import { openCloudFilePage } from "#lib/ts/file-page.svelte";
import type { GitLinkRequest } from "#lib/ts/git";
import { pickFiles } from "#lib/ts/import";
import { app, refreshCloud, setStatus } from "#lib/ts/state.svelte";
import { createCloudFromTemplate, type CreatedKind, type TemplateAuthor, type UniverseTemplate } from "#lib/ts/templates";
import { currentCloudFolder } from "./cloud-actions";
import { close, guard } from "./dialogs.svelte";

export function openTemplates(destination: "local" | "cloud") {
  app.templateDestination = destination;
  app.scope = "templates";
}

export function openTemplatesHere() {
  if (app.scope === "templates") return;
  const inCloud = app.scope === "cloud" && app.account !== null && app.cloudFolder !== "shared" && canChangeActiveSpace();
  openTemplates(inCloud ? "cloud" : "local");
}

export const importCloudZip = () =>
  guard(async () => {
    const [source] = await pickFiles("archives");
    if (!source) return;
    setStatus("Importing the archive...");
    const project = await api.cloudImportZip(source, currentCloudFolder());
    await refreshCloud();
    setStatus(`Imported '${project.name}'`);
  });

export const importCloudDocument = (source: string, language: DocumentLanguage) =>
  guard(async () => {
    setStatus("Converting with pandoc...");
    const project = await api.cloudImportDocument(source, language, currentCloudFolder());
    await refreshCloud();
    setStatus(`Imported '${project.name}'`);
  });

export const convertCloudDocuments = () =>
  guard(async () => {
    const sources = await pickFiles("convertible");
    if (sources.length === 0) return;
    const folderId = currentCloudFolder();
    setStatus("Converting with pandoc...");
    try {
      for (const source of sources) await api.cloudConvertDocument(source, folderId);
    } finally {
      await refreshCloud();
    }
    setStatus(`Converted ${sources.length} document(s) to Typst`);
  });

export async function importCloudRepository(name: string, request: GitLinkRequest) {
  const project = await api.cloudImportRepository(name, request, currentCloudFolder());
  close();
  await refreshCloud();
  setStatus(`Imported '${project.name}'`);
}

export const createCloudMarkdown = (name: string) =>
  guard(async () => {
    const file = await api.cloudCreateMarkdown(name, currentCloudFolder());
    await refreshCloud();
    openCloudFilePage(file.id, file.name);
  });

export async function createCloudTemplateItem(template: UniverseTemplate, title: string, authors: TemplateAuthor[], kind?: CreatedKind) {
  const created = await createCloudFromTemplate(template, title, currentCloudFolder(), authors, kind);
  app.scope = "cloud";
  await refreshCloud();
  setStatus(
    created.authors_filled === false
      ? "This template has no author field to fill in, so add the authors in the document yourself."
      : `Created '${title}'`,
  );
}
