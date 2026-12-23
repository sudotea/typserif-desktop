import * as api from "./api";
import { setError } from "./state.svelte";

export async function runForEach<Item>(items: Item[], action: (item: Item) => Promise<unknown>): Promise<string[]> {
  const failures: string[] = [];
  for (const item of items) {
    try {
      await action(item);
    } catch (error) {
      failures.push(api.errorMessage(error));
    }
  }
  return failures;
}

export function reportFailures(failures: string[], verb: string) {
  if (failures.length === 0) return;
  setError(failures.length === 1 ? failures[0] : `${failures.length} items could not be ${verb}. ${failures[0]}`);
}

export function describeItems(items: { name: string }[]) {
  return items.length === 1 ? `'${items[0].name}'` : `${items.length} items`;
}
