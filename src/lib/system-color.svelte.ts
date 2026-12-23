import * as api from "./api";
import {
  applyTheme,
  loadFollowsSystem,
  loadTheme,
  saveFollowsSystem,
  saveTheme,
  systemAccentOf,
  type SystemAccent,
} from "./theme";

/**
 * The accent color of the system, if it has one, and whether the theme follows it.
 * A hue is saved with the theme, so the next start shows it before the system answers.
 * A grey system makes the app grey, but leaves the saved strength alone.
 */
class SystemColor {
  /** Missing while unknown, and if the system has no accent color. */
  accent = $state.raw<SystemAccent | undefined>();
  isChosen = $state(loadFollowsSystem());
  readonly isFollowed = $derived(this.isChosen && this.accent !== undefined);

  /** Asks again whenever the app comes back, as the user may have changed the color meanwhile. */
  start(): () => void {
    const refresh = () => void this.refresh();
    const refreshIfVisible = () => {
      if (document.visibilityState === "visible") refresh();
    };
    refresh();
    addEventListener("focus", refresh);
    document.addEventListener("visibilitychange", refreshIfVisible);
    return () => {
      removeEventListener("focus", refresh);
      document.removeEventListener("visibilitychange", refreshIfVisible);
    };
  }

  choose(isChosen: boolean) {
    this.isChosen = isChosen;
    saveFollowsSystem(isChosen);
    if (isChosen) this.#apply();
    else applyTheme(loadTheme());
  }

  async refresh() {
    try {
      const rgb = await api.systemAccent();
      this.accent = rgb && systemAccentOf(rgb);
    } catch (error) {
      // The own color stays, and the switch is hidden like on systems without an accent color.
      console.warn("The accent color of the system could not be read", error);
      this.accent = undefined;
    }
    this.#apply();
  }

  #apply() {
    if (!this.isFollowed || !this.accent) return;
    const own = loadTheme();
    if (this.accent.kind === "grey") return applyTheme({ ...own, intensity: 0 });
    const theme = { ...own, hue: this.accent.hue };
    applyTheme(theme);
    saveTheme(theme);
  }
}

export const systemColor = new SystemColor();
