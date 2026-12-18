import { expect, it } from "vitest";
import { CHECKS_PER_HOUR, canCheckAgain } from "./checkLimit";

const NOW = 1_800_000_000_000;
const ONE_MINUTE = 60_000;

function checksAgo(minutes: number, count: number) {
  return Array<number>(count).fill(NOW - minutes * ONE_MINUTE);
}

it("stops after the hourly limit", () => {
  expect(canCheckAgain(checksAgo(5, CHECKS_PER_HOUR - 1), NOW)).toBe(true);
  expect(canCheckAgain(checksAgo(5, CHECKS_PER_HOUR), NOW)).toBe(false);
});

it("allows checks again after an hour", () => {
  expect(canCheckAgain(checksAgo(60, CHECKS_PER_HOUR), NOW)).toBe(true);
});

it("is not blocked by times in the future", () => {
  expect(canCheckAgain(checksAgo(-30, CHECKS_PER_HOUR), NOW)).toBe(true);
});
