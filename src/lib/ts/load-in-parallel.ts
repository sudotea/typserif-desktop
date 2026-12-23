const DEFAULT_LIMIT = 4;

export async function loadInParallel<Item>(
  items: Item[],
  isCurrent: () => boolean,
  load: (item: Item) => Promise<void>,
  limit = DEFAULT_LIMIT,
): Promise<void> {
  let next = 0;

  async function takeItems() {
    while (next < items.length && isCurrent()) {
      const item = items[next];
      next += 1;
      await load(item).catch(() => {});
    }
  }

  await Promise.all(Array.from({ length: Math.min(limit, items.length) }, takeItems));
}
