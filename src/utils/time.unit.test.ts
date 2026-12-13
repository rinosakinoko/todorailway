import { describe, expect, it } from "vitest";
import { secToHourMinSec } from "./time";

describe("secToHourMin", () => {
  it("should convert 0 seconds to 0 hours and 0 minutes correctly", () => {
    expect(secToHourMinSec(0)).toEqual({ hour: 0, min: 0, sec: 0 });
  });
  it("should convert 3600 seconds to 1 hour and 0 minutes correctly", () => {
    expect(secToHourMinSec(3600)).toEqual({ hour: 1, min: 0, sec: 0 });
  });
  it("should convert 5400 seconds to 1 hour and 30 minutes correctly", () => {
    expect(secToHourMinSec(3600 + 1800)).toEqual({ hour: 1, min: 30, sec: 0 });
  });
  it("should convert 1500 seconds to 0 hour and 25 minutes correctly", () => {
    expect(secToHourMinSec(25 * 60)).toEqual({ hour: 0, min: 25, sec: 0 });
  });
});
