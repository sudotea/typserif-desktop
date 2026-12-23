import { get, writable } from "svelte/store";
import { snippet, type Completion, type CompletionContext, type CompletionResult } from "@codemirror/autocomplete";
import type { EditorView } from "@codemirror/view";
import { activeAccountKey } from "#lib/ts/active-account";
import { reviewRequest } from "#lib/ts/review/client";
import { contentToolsRequest } from "#lib/ts/content-tools";
import type { EditorFileKind } from "./file-kind";

export type SnippetLanguage = "any" | "typst" | "latex";

export interface SnippetDraft {
  account_id: string;
  name: string;
  shortcut: string;
  body: string;
  language: SnippetLanguage;
}

export interface Snippet extends SnippetDraft {
  id: string;
  owner_name: string | null;
  can_edit: boolean;
}

const MINIMUM_TYPED = 2;

export const snippetsStore = writable<Snippet[]>([]);
let loadedAccount: string | null = null;

export async function loadSnippets(force = false) {
  const accountKey = activeAccountKey();
  if (loadedAccount === accountKey && !force) return;
  loadedAccount = accountKey;
  const snippets = await reviewRequest<Snippet[]>("GET", "/snippets").catch(() => null);
  if (loadedAccount !== accountKey) return;
  snippetsStore.set(snippets ?? []);
  if (!snippets) loadedAccount = null;
}

export function forgetSnippets() {
  loadedAccount = null;
  snippetsStore.set([]);
}

const snippetPath = (snippetId: string) => `/snippets/${encodeURIComponent(snippetId)}`;

export async function createSnippet(draft: SnippetDraft) {
  await contentToolsRequest("POST", "/snippets", draft);
  await loadSnippets(true);
}

export async function updateSnippet(snippetId: string, draft: SnippetDraft) {
  await contentToolsRequest("PUT", snippetPath(snippetId), draft);
  await loadSnippets(true);
}

export async function deleteSnippet(snippetId: string) {
  await contentToolsRequest("DELETE", snippetPath(snippetId));
  await loadSnippets(true);
}

export function snippetsFor(fileKind: EditorFileKind): Snippet[] {
  return get(snippetsStore).filter((entry) => entry.language === "any" || entry.language === fileKind);
}

export function toTemplate(body: string) {
  return body.replace(/[{}]/g, (brace) => `\\${brace}`).replace(/\$(\d)/g, (_, field) => `\${${field}}`);
}

export function insertSnippet(view: EditorView, body: string) {
  const selection = view.state.selection.main;
  snippet(toTemplate(body))(view, null, selection.from, selection.to);
  view.focus();
}

function asCompletion(entry: Snippet): Completion {
  return {
    label: entry.shortcut,
    detail: entry.name,
    info: entry.owner_name ? `Snippet from ${entry.owner_name}` : "Your snippet",
    type: "text",
    boost: 5,
    apply: snippet(toTemplate(entry.body)),
  };
}

export function snippetCompletions(fileKind: EditorFileKind) {
  return (context: CompletionContext): CompletionResult | null => {
    const word = context.matchBefore(/[\w-]+/);
    if (!word || (word.to - word.from < MINIMUM_TYPED && !context.explicit)) return null;
    const typed = word.text.toLowerCase();
    const options = snippetsFor(fileKind).filter((entry) => entry.shortcut.startsWith(typed)).map(asCompletion);
    return options.length > 0 ? { from: word.from, options, validFor: /^[\w-]*$/ } : null;
  };
}
