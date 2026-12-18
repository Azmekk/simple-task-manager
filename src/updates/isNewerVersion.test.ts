import { expect, it } from "vitest";
import { isNewerVersion } from "./isNewerVersion";

it("recognises newer versions", () => {
  expect(isNewerVersion("v0.3.0", "0.2.0")).toBe(true);
  expect(isNewerVersion("v0.10.0", "0.9.0")).toBe(true);
  expect(isNewerVersion("v1.0.0", "0.9.9")).toBe(true);
});

it("ignores the same, older and unreadable versions", () => {
  expect(isNewerVersion("v0.2.0", "0.2.0")).toBe(false);
  expect(isNewerVersion("v0.1.9", "0.2.0")).toBe(false);
  expect(isNewerVersion("nightly", "0.2.0")).toBe(false);
});
