import { describe, expect, it } from "vitest";
import { formatDuration } from "./format";

describe("formatDuration", () => {
  it("formats whole minutes and seconds", () => {
    expect(formatDuration(0)).toBe("0:00");
    expect(formatDuration(61_000)).toBe("1:01");
    expect(formatDuration(600_000)).toBe("10:00");
  });

  it("pads single-digit seconds", () => {
    expect(formatDuration(5_000)).toBe("0:05");
  });

  it("floors partial seconds instead of rounding", () => {
    expect(formatDuration(1_999)).toBe("0:01");
  });

  it("clamps negative durations to zero rather than showing a negative time", () => {
    expect(formatDuration(-500)).toBe("0:00");
  });
});
