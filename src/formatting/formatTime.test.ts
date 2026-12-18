import { expect, it } from "vitest";
import { formatDuration, formatUptime } from "./formatTime";

it("formats durations with and without hours", () => {
  expect(formatDuration(42)).toBe("0:42");
  expect(formatDuration(247)).toBe("4:07");
  expect(formatDuration(3729)).toBe("1:02:09");
});

it("formats uptime with the two largest units", () => {
  expect(formatUptime(4 * 3600 + 12 * 60)).toBe("4 h 12 min");
  expect(formatUptime(2 * 86_400 + 4 * 3600)).toBe("2 d 4 h");
});
