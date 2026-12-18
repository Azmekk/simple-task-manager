import { expect, it } from "vitest";
import type { SystemUsage } from "@/backend/types";
import { findScaleMaximum, RESOURCES } from "./resources";

const GIGABYTE = 1024 ** 3;

function createUsage(changes: Partial<SystemUsage>): SystemUsage {
  return {
    processorPercent: 0,
    graphicsPercent: 0,
    diskBytesPerSecond: 0,
    networkBitsPerSecond: 0,
    uptimeSeconds: 0,
    memory: {
      usedBytes: 21.5 * GIGABYTE,
      totalBytes: 27.8 * GIGABYTE,
      installedBytes: 32 * GIGABYTE,
      committedBytes: 0,
      commitLimitBytes: 0,
      cachedBytes: 0,
      pagedPoolBytes: 0,
      nonPagedPoolBytes: 0,
    },
    ...changes,
  };
}

it("always shows how much memory there is", () => {
  expect(RESOURCES.memory.format(createUsage({}))).toBe("21.5 / 27.8 GB");
  expect(findScaleMaximum(RESOURCES.memory, [createUsage({})])).toBe(27.8 * GIGABYTE);
});

it("scales speeds to the highest recent value", () => {
  const history = [
    createUsage({ networkBitsPerSecond: 90_000_000 }),
    createUsage({ networkBitsPerSecond: 5 }),
  ];
  expect(findScaleMaximum(RESOURCES.network, history)).toBe(90_000_000);
  expect(findScaleMaximum(RESOURCES.network, [])).toBe(1_000_000);
});
