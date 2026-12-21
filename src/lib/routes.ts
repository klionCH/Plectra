export type Route =
  | { page: "albums" }
  | { page: "artists" }
  | { page: "songs" }
  | { page: "album"; id: number }
  | { page: "artist"; name: string };

const ALBUM = /^#\/album\/(\d+)$/;
const ARTIST = /^#\/artist\/(.+)$/;

export const albumLink = (id: number): string => `#/album/${id}`;
export const artistLink = (name: string): string => `#/artist/${encodeURIComponent(name)}`;

/** Anything unknown leads to the albums, which is where the app starts. */
export function parseRoute(hash: string): Route {
  if (hash === "#/artists") return { page: "artists" };
  if (hash === "#/songs") return { page: "songs" };
  const album = ALBUM.exec(hash);
  if (album) return { page: "album", id: Number(album[1]) };
  const artist = ARTIST.exec(hash);
  if (artist) return { page: "artist", name: decodeURIComponent(artist[1]) };
  return { page: "albums" };
}
