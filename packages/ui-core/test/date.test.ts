import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import {
  addDays,
  addMonths,
  daysInMonth,
  endOfMonth,
  isLeapYear,
  isoWeek,
  localeWeekStart,
  matchesDate,
  monthWeeks,
  moveDate,
  ordinal,
  parseDate,
  pickRange,
  startOfWeek,
  todayDate,
  weekdayNames,
  weekNumber,
} from "../src/components/date.ts";
import { parseDateInput, parseRangeInput, parseTime } from "../src/components/date-picker.ts";

describe("parseDate", () => {
  test("拒绝不存在的日期和别的写法", () => {
    for (const input of ["", "2026-02-29", "2026-13-01", "2026-00-10", "2026-04-31", "2026-4-1", "04/01/2026", "x"]) {
      expect(parseDate(input)).toBeNull();
    }
    expect(parseDate(null)).toBeNull();
    expect(parseDate("2024-02-29")).toEqual({ year: 2024, month: 2, day: 29 });
  });
});

describe("闰年与月末", () => {
  test("整百年只有能被 400 整除才是闰年", () => {
    expect([1900, 2000, 2024, 2026, 2100].map(isLeapYear)).toEqual([false, true, true, false, false]);
    expect(daysInMonth(2000, 2)).toBe(29);
    expect(daysInMonth(2100, 2)).toBe(28);
  });

  test("加月落到目标月的月末,跨年进位", () => {
    expect(addMonths("2026-01-31", 1)).toBe("2026-02-28");
    expect(addMonths("2024-01-31", 1)).toBe("2024-02-29");
    expect(addMonths("2024-02-29", 12)).toBe("2025-02-28");
    expect(addMonths("2026-03-31", -1)).toBe("2026-02-28");
    expect(addMonths("2026-11-30", 3)).toBe("2027-02-28");
    expect(addMonths("2026-01-15", -13)).toBe("2024-12-15");
    expect(endOfMonth("2028-02-01")).toBe("2028-02-29");
  });

  test("加天跨月跨年", () => {
    expect(addDays("2026-12-31", 1)).toBe("2027-01-01");
    expect(addDays("2024-03-01", -1)).toBe("2024-02-29");
    expect(addDays("0099-12-31", 1)).toBe("0100-01-01");
  });
});

describe("夏令时", () => {
  const zone = process.env.TZ;
  beforeAll(() => {
    process.env.TZ = "America/New_York";
  });
  afterAll(() => {
    if (zone === undefined) delete process.env.TZ;
    else process.env.TZ = zone;
  });

  test("切换日前后逐天走不重复、不跳过", () => {
    for (const start of ["2026-03-06", "2026-10-30"]) {
      const days = Array.from({ length: 5 }, (_, index) => addDays(start, index));
      expect(new Set(days).size).toBe(5);
      expect(days.map((day) => ordinal(day) - ordinal(start))).toEqual([0, 1, 2, 3, 4]);
    }
    expect(addDays("2026-03-07", 1)).toBe("2026-03-08");
    expect(addDays("2026-11-01", 1)).toBe("2026-11-02");
  });

  test("today 取本地日历日", () => {
    expect(todayDate(new Date(2026, 2, 8, 0, 30))).toBe("2026-03-08");
    expect(todayDate(new Date(2026, 10, 1, 23, 59))).toBe("2026-11-01");
  });
});

describe("周起始", () => {
  // 2026-10-01 是周四。
  test("月网格按周起始对齐", () => {
    expect(monthWeeks("2026-10-01", 0)[0]?.[0]).toBe("2026-09-27");
    expect(monthWeeks("2026-10-01", 1)[0]?.[0]).toBe("2026-09-28");
    expect(monthWeeks("2026-10-01", 6)[0]?.[0]).toBe("2026-09-26");
    for (const week of monthWeeks("2026-10-01", 1)) expect(week).toHaveLength(7);
  });

  test("行数随月份在 4 到 6 之间", () => {
    expect(monthWeeks("2026-02-01", 0)).toHaveLength(4);
    expect(monthWeeks("2026-08-01", 0)).toHaveLength(6);
  });

  test("起始日当天就是本周第一天", () => {
    expect(startOfWeek("2026-09-27", 0)).toBe("2026-09-27");
    expect(startOfWeek("2026-09-27", 1)).toBe("2026-09-21");
  });

  test("星期名按起始日轮转", () => {
    expect(weekdayNames(1)[0]?.long).toBe("Monday");
    expect(weekdayNames(1)[6]?.long).toBe("Sunday");
    expect(weekdayNames(0)[0]?.short).toBe("Su");
  });

  test("locale 决定默认周起始", () => {
    expect(localeWeekStart("en-US")).toBe(0);
    expect(localeWeekStart("de-DE")).toBe(1);
  });

  test("周数在年初年末归属正确", () => {
    expect(isoWeek("2027-01-01")).toBe(53);
    expect(isoWeek("2025-12-29")).toBe(1);
    expect(weekNumber("2026-12-27", 0, 1)).toBe(1);
  });
});

describe("禁用日期与范围", () => {
  test("匹配器", () => {
    expect(matchesDate("2026-10-03", { dayOfWeek: [0, 6] })).toBe(true);
    expect(matchesDate("2026-10-05", { before: "2026-10-05" })).toBe(false);
    expect(matchesDate("2026-10-04", { before: "2026-10-05" })).toBe(true);
    expect(matchesDate("2026-10-07", { from: "2026-10-07", to: "2026-10-09" })).toBe(true);
    expect(matchesDate("2026-10-10", [{ from: "2026-10-07", to: "2026-10-09" }, "2026-10-10"])).toBe(true);
  });

  test("终点早于起点时交换", () => {
    expect(pickRange({ from: "2026-10-10" }, true, "2026-10-05").value).toEqual({
      from: "2026-10-05",
      to: "2026-10-10",
    });
  });

  test("超出 min/max 或跨过不可用日时从所点日期重新开始", () => {
    const from = { from: "2026-10-10" };
    expect(pickRange(from, true, "2026-10-12", { min: 3 })).toEqual({ value: { from: "2026-10-12" }, picking: true });
    expect(pickRange(from, true, "2026-10-20", { max: 7 })).toEqual({ value: { from: "2026-10-20" }, picking: true });
    expect(pickRange(from, true, "2026-10-14", { disabled: "2026-10-12" })).toEqual({
      value: { from: "2026-10-14" },
      picking: true,
    });
    expect(pickRange(from, true, "2026-10-17", { min: 7, max: 7 }).picking).toBe(false);
  });

  test("键盘移动跳过不可用日,并停在 startMonth 边界", () => {
    const options = { weekStartsOn: 0 };
    expect(moveDate("2026-10-02", "ArrowRight", { ...options, disabled: { dayOfWeek: [0, 6] } })).toBe("2026-10-05");
    expect(moveDate("2026-10-01", "ArrowLeft", { ...options, startMonth: "2026-10-01" })).toBe("2026-10-01");
    expect(moveDate("2026-01-31", "PageDown", options)).toBe("2026-02-28");
    expect(moveDate("2026-10-02", "ArrowRight", { ...options, disabled: () => true })).toBe("2026-10-02");
    expect(moveDate("2026-10-02", "a", options)).toBeNull();
  });
});

describe("文本输入", () => {
  const options = { today: "2026-12-30", locale: "en-US" };

  test("认得 ISO、数字、月份名和相对词", () => {
    expect(parseDateInput("2026-3-5", options)).toBe("2026-03-05");
    expect(parseDateInput("3/5/27", options)).toBe("2027-03-05");
    expect(parseDateInput("5/3", { ...options, locale: "en-GB" })).toBe("2026-03-05");
    expect(parseDateInput("March 5th, 2027", options)).toBe("2027-03-05");
    expect(parseDateInput("tomorrow", options)).toBe("2026-12-31");
  });

  test("不存在的日期和无法识别的写法返回 null", () => {
    for (const input of ["", "2/29/2027", "13/1", "march", "soon", "2026-04-31"]) {
      expect(parseDateInput(input, options)).toBeNull();
    }
  });

  test("范围两端顺序任意", () => {
    expect(parseRangeInput("mar 9 - mar 2", options)).toEqual({ from: "2026-03-02", to: "2026-03-09" });
    expect(parseRangeInput("mar 2 to junk", options)).toBeNull();
  });

  test("时间", () => {
    expect(parseTime("930")).toBe("09:30");
    expect(parseTime("12am")).toBe("00:00");
    expect(parseTime("12pm")).toBe("12:00");
    expect(parseTime("11:30 PM")).toBe("23:30");
    for (const input of ["", "25", "9:75", "13pm", "noon"]) expect(parseTime(input)).toBeNull();
  });
});
