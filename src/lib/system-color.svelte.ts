import * as api from "./api";
import {
  applyTheme,
  hueOf,
  loadFollowsSystem,
  loadTheme,
  saveFollowsSystem,
  saveTheme,
} from "./theme";

/**
 * The accent color of the system, if it has one, and whether the theme takes its hue.
 * The hue is saved with the theme, so the next start shows it before the system answers.
 */
class SystemColor {
  /** Missing while unknown, and if the system has no accent color. */
  hue = $state<number | undefined>();
  isChosen = $state(loadFollowsSystem());
  readonly isFollowed = $derived(this.isChosen && this.hue !== undefined);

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
    this.#apply();
  }

  async refresh() {
    try {
      const accent = await api.systemAccent();
      this.hue = accent && hueOf(accent);
    } catch (error) {
      // The own color stays, and the switch is hidden like on systems without an accent color.
      console.warn("The accent color of the system could not be read", error);
      this.hue = undefined;
    }
    this.#apply();
  }

  #apply() {
    const hue = this.hue;
    if (!this.isChosen || hue === undefined) return;
    const theme = { ...loadTheme(), hue };
    applyTheme(theme);
    saveTheme(theme);
  }
}

export const systemColor = new SystemColor();
