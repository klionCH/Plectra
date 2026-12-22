import type { Player } from "./player.svelte";
import { VOLUME_KEY_STEP } from "./volume.ts";

const SEEK_STEP_SECONDS = 10;
const TEXT_FIELDS = "input, textarea, select";

/** Ctrl on most systems, Cmd on Apple devices. Either is accepted everywhere. */
export const COMMAND_KEY = /Mac|iPhone|iPad/.test(navigator.userAgent) ? "Cmd" : "Ctrl";

export type Action = "toggle" | "next" | "previous" | "forward" | "back" | "louder" | "quieter";

/** A key press, reduced to what decides its shortcut. */
export interface KeyPress {
  key: string;
  withCommand: boolean;
  withShift: boolean;
  withAlt: boolean;
  isHeld: boolean;
  isTyping: boolean;
}

/** In the order the settings show them. */
const COMBINATIONS: Record<Action, string> = {
  toggle: "Space",
  next: "Command+ArrowRight",
  previous: "Command+ArrowLeft",
  forward: "Shift+ArrowRight",
  back: "Shift+ArrowLeft",
  louder: "Command+ArrowUp",
  quieter: "Command+ArrowDown",
};
const ACTIONS_IN_ORDER = Object.keys(COMBINATIONS) as Action[];
const SHORTCUTS = new Map(ACTIONS_IN_ORDER.map((action) => [COMBINATIONS[action], action]));

/** Holding these keys repeats them. Anything else would flip back and forth. */
const REPEATABLE = new Set<Action>(["forward", "back", "louder", "quieter"]);

const ACTIONS: Record<Action, (player: Player) => void> = {
  toggle: (player) => player.toggle(),
  next: (player) => player.next(),
  previous: (player) => player.previous(),
  forward: (player) => player.seekBy(SEEK_STEP_SECONDS),
  back: (player) => player.seekBy(-SEEK_STEP_SECONDS),
  louder: (player) => player.changeVolume(VOLUME_KEY_STEP),
  quieter: (player) => player.changeVolume(-VOLUME_KEY_STEP),
};

const DESCRIPTIONS: Record<Action, string> = {
  toggle: "Play or pause",
  next: "Next song",
  previous: "Previous song",
  forward: `Forward ${SEEK_STEP_SECONDS} seconds`,
  back: `Back ${SEEK_STEP_SECONDS} seconds`,
  louder: "Louder",
  quieter: "Quieter",
};

const KEY_NAMES: Record<string, string> = {
  Command: COMMAND_KEY,
  ArrowRight: "Right",
  ArrowLeft: "Left",
  ArrowUp: "Up",
  ArrowDown: "Down",
};

/** How people read a combination, e.g. "Ctrl+Right". */
const readable = (combination: string): string =>
  combination
    .split("+")
    .map((key) => KEY_NAMES[key] ?? key)
    .join("+");

/** The keys to show next to a button, so people can find the shortcut. */
export const keysFor = (action: Action): string => readable(COMBINATIONS[action]);

export const ALL_SHORTCUTS = ACTIONS_IN_ORDER.map((action) => ({
  keys: keysFor(action),
  description: DESCRIPTIONS[action],
}));

export function shortcutFor(press: KeyPress): Action | undefined {
  if (press.isTyping) return undefined;
  const action = SHORTCUTS.get(combination(press));
  if (action && press.isHeld && !REPEATABLE.has(action)) return undefined;
  return action;
}

function combination({ key, withCommand, withShift, withAlt }: KeyPress): string {
  const keyName = key === " " ? "Space" : key;
  const modifiers = [withCommand && "Command", withShift && "Shift", withAlt && "Alt"];
  return [...modifiers.filter(Boolean), keyName].join("+");
}

/**
 * Lets the keyboard control the player while the window has focus. Keys that a control on the page
 * already used, and keys typed into a text field, stay with them. Returns a function that stops it.
 */
export function followShortcuts(target: EventTarget, player: Player): () => void {
  const onKeyDown = (event: Event) => {
    const keyEvent = event as KeyboardEvent;
    if (keyEvent.defaultPrevented) return;
    const action = shortcutFor(pressOf(keyEvent));
    if (!action) return;
    keyEvent.preventDefault();
    ACTIONS[action](player);
  };
  // Browsers press a focused button when Space is released. Space already played or paused.
  const onKeyUp = (event: Event) => {
    const keyEvent = event as KeyboardEvent;
    if (keyEvent.key === " " && !isTextField(keyEvent.target)) keyEvent.preventDefault();
  };
  target.addEventListener("keydown", onKeyDown);
  target.addEventListener("keyup", onKeyUp);
  return () => {
    target.removeEventListener("keydown", onKeyDown);
    target.removeEventListener("keyup", onKeyUp);
  };
}

const pressOf = (event: KeyboardEvent): KeyPress => ({
  key: event.key,
  withCommand: event.ctrlKey || event.metaKey,
  withShift: event.shiftKey,
  withAlt: event.altKey,
  isHeld: event.repeat,
  isTyping: isTextField(event.target),
});

/** Sliders count too: their arrow keys and Space belong to them. */
const isTextField = (target: EventTarget | null): boolean =>
  target instanceof HTMLElement && (target.isContentEditable || target.matches(TEXT_FIELDS));
