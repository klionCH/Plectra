export const REPEATS = ["off", "all", "one"] as const;
/** Whether the queue starts again at its end, or the song itself does. */
export type Repeat = (typeof REPEATS)[number];

/** `key` tells two entries of the same song apart. */
export type Entry<Item> = { readonly key: number; readonly item: Item };

/** The songs that are playing, in order. Changing the library does not change a running queue. */
export type Queue<Item> = {
  readonly entries: readonly Entry<Item>[];
  readonly position: number;
  /** The order to return to when shuffle is turned off. Null while shuffle is off. */
  readonly unshuffled: readonly Entry<Item>[] | null;
  readonly nextKey: number;
};

export const EMPTY: Queue<never> = { entries: [], position: 0, unshuffled: null, nextKey: 0 };

export function createQueue<Item>(items: readonly Item[], position: number): Queue<Item> {
  const entries = items.map((item, key) => ({ key, item }));
  return { entries, position, unshuffled: null, nextKey: entries.length };
}

export const current = <Item>(queue: Queue<Item>): Entry<Item> | undefined =>
  queue.entries[queue.position];

export const upcoming = <Item>(queue: Queue<Item>): readonly Entry<Item>[] =>
  queue.entries.slice(queue.position + 1);

export const hasNext = <Item>(queue: Queue<Item>): boolean =>
  queue.position + 1 < queue.entries.length;

export const next = <Item>(queue: Queue<Item>): Queue<Item> =>
  hasNext(queue) ? { ...queue, position: queue.position + 1 } : queue;

export const previous = <Item>(queue: Queue<Item>): Queue<Item> =>
  queue.position > 0 ? { ...queue, position: queue.position - 1 } : queue;

export const first = <Item>(queue: Queue<Item>): Queue<Item> => ({ ...queue, position: 0 });

export function jumpTo<Item>(queue: Queue<Item>, key: number): Queue<Item> {
  const position = indexOf(queue.entries, key);
  return position < 0 ? queue : { ...queue, position };
}

/** The current song stays and comes first, so every other song still plays exactly once. */
export function shuffle<Item>(queue: Queue<Item>, random: () => number): Queue<Item> {
  const playing = current(queue);
  if (!playing || queue.unshuffled) return queue;
  const others = queue.entries.filter((entry) => entry !== playing);
  for (let last = others.length - 1; last > 0; last--) {
    const chosen = Math.floor(random() * (last + 1));
    [others[last], others[chosen]] = [others[chosen], others[last]];
  }
  return { ...queue, entries: [playing, ...others], position: 0, unshuffled: queue.entries };
}

export function unshuffle<Item>(queue: Queue<Item>): Queue<Item> {
  const playing = current(queue);
  if (!playing || !queue.unshuffled) return queue;
  const entries = queue.unshuffled;
  return { ...queue, entries, position: indexOf(entries, playing.key), unshuffled: null };
}

export function playNext<Item>(queue: Queue<Item>, item: Item): Queue<Item> {
  const playing = current(queue);
  if (!playing) return createQueue([item], 0);
  const entry = { key: queue.nextKey, item };
  const insert = (entries: readonly Entry<Item>[]) =>
    entries.toSpliced(indexOf(entries, playing.key) + 1, 0, entry);
  return {
    ...queue,
    entries: insert(queue.entries),
    unshuffled: queue.unshuffled && insert(queue.unshuffled),
    nextKey: queue.nextKey + 1,
  };
}

/** Removes a song that has not played yet. */
export function remove<Item>(queue: Queue<Item>, key: number): Queue<Item> {
  if (indexOf(queue.entries, key) <= queue.position) return queue;
  const isKept = (entry: Entry<Item>) => entry.key !== key;
  return {
    ...queue,
    entries: queue.entries.filter(isKept),
    unshuffled: queue.unshuffled && queue.unshuffled.filter(isKept),
  };
}

/** Moves an upcoming song. `place` counts from the song that plays next, which is 0. */
export function move<Item>(queue: Queue<Item>, key: number, place: number): Queue<Item> {
  const from = indexOf(queue.entries, key);
  const firstUpcoming = queue.position + 1;
  if (from < firstUpcoming) return queue;
  const to = Math.min(Math.max(firstUpcoming + place, firstUpcoming), queue.entries.length - 1);
  const entries = queue.entries.toSpliced(from, 1).toSpliced(to, 0, queue.entries[from]);
  return { ...queue, entries };
}

const indexOf = <Item>(entries: readonly Entry<Item>[], key: number): number =>
  entries.findIndex((entry) => entry.key === key);
