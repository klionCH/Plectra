import { loadBehavior, saveBehavior, type Behavior } from "./behavior";

/** The choices from the settings. Change them with `changeBehavior`, which also saves them. */
export const behavior: Behavior = $state(loadBehavior());

export function changeBehavior(change: Partial<Behavior>) {
  Object.assign(behavior, change);
  saveBehavior(behavior);
}
