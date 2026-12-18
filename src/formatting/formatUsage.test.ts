import { describe, expect, it } from "vitest";
import {
  formatBytes,
  formatMemoryOfTotal,
  formatNetworkSpeed,
  formatNetworkSpeedInBytes,
  formatPercent,
} from "./formatUsage";

const GIGABYTE = 1024 ** 3;

describe("formatUsage", () => {
  it("shows used and total memory together", () => {
    expect(formatMemoryOfTotal(21.5 * GIGABYTE, 27.8 * GIGABYTE)).toBe("21.5 / 27.8 GB");
  });

  it("picks a readable memory unit", () => {
    expect(formatBytes(1.5 * GIGABYTE)).toBe("1.5 GB");
    expect(formatBytes(640 * 1024 ** 2)).toBe("640 MB");
    expect(formatBytes(2048)).toBe("2 KB");
  });

  it("converts network speed from bits to bytes", () => {
    expect(formatNetworkSpeed(4_000_000)).toBe("4.0 Mbps");
    expect(formatNetworkSpeed(43_000)).toBe("43 Kbps");
    expect(formatNetworkSpeedInBytes(4_000_000)).toBe("500 KB/s, 0.50 MB/s");
  });

  it("keeps a decimal only for small percentages", () => {
    expect(formatPercent(3.14)).toBe("3.1%");
    expect(formatPercent(42.4)).toBe("42%");
  });
});
