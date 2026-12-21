/** The songs that are playing, in order. Changing the library does not change a running queue. */
export type Queue<Item> = { readonly items: readonly Item[]; readonly position: number };

export const current = <Item>(queue: Queue<Item>): Item | undefined => queue.items[queue.position];

export const hasNext = <Item>(queue: Queue<Item>): boolean =>
  queue.position + 1 < queue.items.length;

export const hasPrevious = <Item>(queue: Queue<Item>): boolean => queue.position > 0;

export const next = <Item>(queue: Queue<Item>): Queue<Item> =>
  hasNext(queue) ? { ...queue, position: queue.position + 1 } : queue;

export const previous = <Item>(queue: Queue<Item>): Queue<Item> =>
  hasPrevious(queue) ? { ...queue, position: queue.position - 1 } : queue;
