export type Route =
  | { page: "albums" }
  | { page: "artists" }
  | { page: "songs" }
  | { page: "queue" }
  | { page: "settings" }
  | { page: "playlists" }
  | { page: "playlist"; file: string }
  | { page: "search"; query: string }
  | { page: "album"; id: number }
  | { page: "artist"; name: string };

const ALBUM = /^#\/album\/(\d+)$/;
const SEARCH = /^#\/search\/?(.*)$/;
const PLAYLIST = /^#\/playlist\/(.+)$/;
const ARTIST = /^#\/artist\/(.+)$/;

export const albumLink = (id: number): string => `#/album/${id}`;
export const artistLink = (name: string): string => `#/artist/${encodeURIComponent(name)}`;

export const playlistLink = (file: string): string => `#/playlist/${encodeURIComponent(file)}`;

export const QUEUE_LINK = "#/queue";
export const SETTINGS_LINK = "#/settings";
export const PLAYLISTS_LINK = "#/playlists";
export const searchLink = (query: string): string => `#/search/${encodeURIComponent(query)}`;

/** Anything unknown leads to the albums, which is where the app starts. */
export function parseRoute(hash: string): Route {
  if (hash === "#/artists") return { page: "artists" };
  if (hash === "#/songs") return { page: "songs" };
  if (hash === QUEUE_LINK) return { page: "queue" };
  if (hash === SETTINGS_LINK) return { page: "settings" };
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
