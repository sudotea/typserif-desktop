import { readable } from "svelte/store";
import { activeAccountKey } from "#lib/ts/active-account";
import { reviewRequest } from "#lib/ts/review/client";
import { app } from "#lib/ts/state.svelte";

export interface GrammarSegment {
  text?: string;
  markup?: string;
}

export interface GrammarMatch {
  offset: number;
  length: number;
  message: string;
  short_message: string;
  replacements: string[];
  rule_id: string;
  category: string;
}

const statusByAccount = new Map<string, Promise<boolean>>();

export function grammarAvailable(): Promise<boolean> {
  if (!app.account) return Promise.resolve(false);
  const accountKey = activeAccountKey();
  const known = statusByAccount.get(accountKey);
  if (known) return known;
  const request = reviewRequest<{ available: boolean }>("GET", "/grammar")
    .then((status) => status.available === true)
    .catch(() => false);
  statusByAccount.set(accountKey, request);
  return request;
}

export const grammarAvailableStore = readable(false, (set) => {
  grammarAvailable().then(set);
});

export async function checkGrammar(segments: GrammarSegment[], language: string, signal: AbortSignal): Promise<GrammarMatch[]> {
  const matches = await reviewRequest<GrammarMatch[]>("POST", "/grammar", { segments, language });
  if (signal.aborted) throw new Error("cancelled");
  return matches;
}
