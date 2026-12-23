export const SETTINGS_SECTIONS = ["theme", "behavior", "shortcuts", "nextcloud"] as const;
export type SettingsSection = (typeof SETTINGS_SECTIONS)[number];

export type Route =
  | { page: "albums" }
  | { page: "artists" }
  | { page: "songs" }
  | { page: "queue" }
  | { page: "settings"; section?: SettingsSection }
  | { page: "playlists" }
  | { page: "playlist"; file: string }
  | { page: "search"; query: string }
  | { page: "album"; id: number }
  | { page: "artist"; name: string };

const ALBUM = /^#\/album\/(\d+)$/;
const SEARCH = /^#\/search\/?(.*)$/;
const PLAYLIST = /^#\/playlist\/(.+)$/;
const ARTIST = /^#\/artist\/(.+)$/;
const SETTINGS = /^#\/settings\/(.+)$/;

export const albumLink = (id: number): string => `#/album/${id}`;
export const artistLink = (name: string): string => `#/artist/${encodeURIComponent(name)}`;

export const playlistLink = (file: string): string => `#/playlist/${encodeURIComponent(file)}`;

export const QUEUE_LINK = "#/queue";
export const SETTINGS_LINK = "#/settings";
export const settingsLink = (section: SettingsSection): string => `${SETTINGS_LINK}/${section}`;
export const PLAYLISTS_LINK = "#/playlists";
export const searchLink = (query: string): string => `#/search/${encodeURIComponent(query)}`;

/** Anything unknown leads to the albums, which is where the app starts. */
export function parseRoute(hash: string): Route {
  if (hash === "#/artists") return { page: "artists" };
  if (hash === "#/songs") return { page: "songs" };
  if (hash === QUEUE_LINK) return { page: "queue" };
  if (hash === SETTINGS_LINK) return { page: "settings" };
  const settings = SETTINGS.exec(hash);
  if (settings) return settingsRoute(settings[1]);
  if (hash === PLAYLISTS_LINK) return { page: "playlists" };
  const playlist = PLAYLIST.exec(hash);
  if (playlist) return { page: "playlist", file: decodeURIComponent(playlist[1]) };
  const search = SEARCH.exec(hash);
  if (search) return { page: "search", query: decodeURIComponent(search[1]) };
  const album = ALBUM.exec(hash);
  if (album) return { page: "album", id: Number(album[1]) };
  const artist = ARTIST.exec(hash);
  if (artist) return { page: "artist", name: decodeURIComponent(artist[1]) };
  return { page: "albums" };
}

/** An unknown section shows the list of all sections. */
function settingsRoute(name: string): Route {
  const section = SETTINGS_SECTIONS.find((known) => known === name);
  return section ? { page: "settings", section } : { page: "settings" };
}
