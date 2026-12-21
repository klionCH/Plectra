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
