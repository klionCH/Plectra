const SECONDS_PER_MINUTE = 60;
const MINUTES_PER_HOUR = 60;

const twoDigits = (value: number) => String(value).padStart(2, "0");

/** 65 becomes "1:05", 3725 becomes "1:02:05". */
export function formatTime(totalSeconds: number): string {
  const wholeSeconds = Math.floor(totalSeconds);
  const seconds = wholeSeconds % SECONDS_PER_MINUTE;
  const totalMinutes = Math.floor(wholeSeconds / SECONDS_PER_MINUTE);
  const hours = Math.floor(totalMinutes / MINUTES_PER_HOUR);
  if (hours === 0) return `${totalMinutes}:${twoDigits(seconds)}`;
  return `${hours}:${twoDigits(totalMinutes % MINUTES_PER_HOUR)}:${twoDigits(seconds)}`;
}

/** "today at 14:02", "yesterday at 9:15" or "on 3 December 2026", in the local time zone. */
export function describeDay(time: Date, now: Date): string {
  const clock = `${time.getHours()}:${twoDigits(time.getMinutes())}`;
  if (isSameDay(time, now)) return `today at ${clock}`;
  const yesterday = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1);
  if (isSameDay(time, yesterday)) return `yesterday at ${clock}`;
  return `on ${time.toLocaleDateString("en-GB", { day: "numeric", month: "long", year: "numeric" })}`;
}

const isSameDay = (one: Date, other: Date) => one.toDateString() === other.toDateString();

/** A total length in rounded minutes: "25 min", or "1 h 5 min" from an hour on. */
export function describeLength(totalSeconds: number): string {
  const minutes = Math.round(totalSeconds / SECONDS_PER_MINUTE);
  const hours = Math.floor(minutes / MINUTES_PER_HOUR);
  if (hours === 0) return `${minutes} min`;
  return `${hours} h ${minutes % MINUTES_PER_HOUR} min`;
}
