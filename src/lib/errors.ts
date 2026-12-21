import { ApiError } from "./api";

export function messageFor(error: unknown): string {
  if (error instanceof ApiError) return error.message;
  console.error(error);
  return "Something went wrong inside the app. Restart it and try again.";
}

export const isUnreachable = (error: unknown) =>
  error instanceof ApiError && error.kind === "unreachable";

export const wasCancelled = (error: unknown) =>
  error instanceof ApiError && error.kind === "cancelled";
