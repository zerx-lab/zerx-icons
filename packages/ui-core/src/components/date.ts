/**
 * 日历与日期选择器用的纯函数。日期一律是 `YYYY-MM-DD` 字符串,按本地日历日比较:
 * 换算成 epoch 日序号后做整数运算,不带时刻和时区,夏令时不会让某天消失或重复。
 * 名称用 `Intl`,不带任何依赖。
 */

export type WeekStart = 0 | 1 | 2 | 3 | 4 | 5 | 6;

export interface DateRange {
  from: string;
  to?: string | undefined;
}

export type CalendarValue = string | DateRange | null;

export type DateMatcher =
  | string
  | { from: string; to: string }
  | { before: string; after?: string | undefined }
  | { after: string; before?: string | undefined }
  | { dayOfWeek: readonly number[] }
  | ((date: string) => boolean);

export type DateMatchers = DateMatcher | readonly DateMatcher[];

export interface DateParts {
  year: number;
  /** 1–12。 */
  month: number;
  day: number;
}

const DAY = 86_400_000;
const ISO = /^(\d{4})-(\d{2})-(\d{2})$/;

export function isLeapYear(year: number): boolean {
  return year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0);
}

/** `month` 是 1–12。 */
export function daysInMonth(year: number, month: number): number {
  if (month === 2) return isLeapYear(year) ? 29 : 28;
  return month === 4 || month === 6 || month === 9 || month === 11 ? 30 : 31;
}

function utc(year: number, month: number, day: number): number {
  const date = new Date(0);
  // `Date.UTC` 把 0–99 当成 1900+。
  date.setUTCFullYear(year, month - 1, day);
  return date.getTime();
}

function pad(value: number, width = 2): string {
  return String(value).padStart(width, "0");
}

export function formatDate(year: number, month: number, day: number): string {
  return `${pad(year, 4)}-${pad(month)}-${pad(day)}`;
}

/** 格式不对或日期不存在(2/30、13 月)时返回 `null`。 */
export function parseDate(value: string | null | undefined): DateParts | null {
  const match = value ? ISO.exec(value) : null;
  if (!match) return null;
  const year = Number(match[1]);
  const month = Number(match[2]);
  const day = Number(match[3]);
  if (month < 1 || month > 12 || day < 1 || day > daysInMonth(year, month)) return null;
  return { year, month, day };
}

export function isDate(value: unknown): value is string {
  return typeof value === "string" && parseDate(value) !== null;
}

/** epoch 日序号。调用方保证是合法日期。 */
export function ordinal(date: string): number {
  return utc(Number(date.slice(0, 4)), Number(date.slice(5, 7)), Number(date.slice(8, 10))) / DAY;
}

export function fromOrdinal(value: number): string {
  const date = new Date(value * DAY);
  return formatDate(date.getUTCFullYear(), date.getUTCMonth() + 1, date.getUTCDate());
}

export function addDays(date: string, days: number): string {
  return fromOrdinal(ordinal(date) + days);
}

/** 目标月没有这一天时落到月末(1/31 加一个月是 2/28 或 2/29)。 */
export function addMonths(date: string, months: number): string {
  const parts = parseDate(date) as DateParts;
  const index = parts.year * 12 + parts.month - 1 + months;
  const year = Math.floor(index / 12);
  const month = index - year * 12 + 1;
  return formatDate(year, month, Math.min(parts.day, daysInMonth(year, month)));
}

export function startOfMonth(date: string): string {
  return `${date.slice(0, 8)}01`;
}

export function endOfMonth(date: string): string {
  const year = Number(date.slice(0, 4));
  const month = Number(date.slice(5, 7));
  return formatDate(year, month, daysInMonth(year, month));
}

export function sameMonth(a: string, b: string): boolean {
  return a.slice(0, 7) === b.slice(0, 7);
}

/** `to` 所在月减 `from` 所在月。 */
export function monthsBetween(from: string, to: string): number {
  const index = (date: string) => Number(date.slice(0, 4)) * 12 + Number(date.slice(5, 7));
  return index(to) - index(from);
}

/** 0 是周日。 */
export function weekday(date: string): number {
  return new Date(ordinal(date) * DAY).getUTCDay();
}

export function startOfWeek(date: string, weekStartsOn: number): string {
  return addDays(date, -((weekday(date) - weekStartsOn + 7) % 7));
}

export function endOfWeek(date: string, weekStartsOn: number): string {
  return addDays(startOfWeek(date, weekStartsOn), 6);
}

/** 覆盖整月的周,每周 7 天(含邻月日期),4–6 行。 */
export function monthWeeks(month: string, weekStartsOn: number): string[][] {
  const first = ordinal(startOfWeek(startOfMonth(month), weekStartsOn));
  const last = ordinal(endOfMonth(month));
  const weeks: string[][] = [];
  for (let start = first; start <= last; start += 7) {
    weeks.push(Array.from({ length: 7 }, (_, index) => fromOrdinal(start + index)));
  }
  return weeks;
}

/** 第 1 周是含 1 月 `firstWeekContains` 日的那一周;ISO 8601 是周一起始、含 1 月 4 日。 */
export function weekNumber(date: string, weekStartsOn: number, firstWeekContains: number): number {
  const start = ordinal(startOfWeek(date, weekStartsOn));
  const weekOne = (year: number) => ordinal(startOfWeek(formatDate(year, 1, firstWeekContains), weekStartsOn));
  let year = Number(date.slice(0, 4)) + 1;
  while (weekOne(year) > start) year--;
  return Math.floor((start - weekOne(year)) / 7) + 1;
}

export function isoWeek(date: string): number {
  return weekNumber(date, 1, 4);
}

/** 本地日期。 */
export function todayDate(now: Date = new Date()): string {
  return formatDate(now.getFullYear(), now.getMonth() + 1, now.getDate());
}

/** UTC 日期:服务端渲染与水合用,两端一致。 */
export function utcTodayDate(now: Date = new Date()): string {
  return formatDate(now.getUTCFullYear(), now.getUTCMonth() + 1, now.getUTCDate());
}

/* ── 匹配器 ── */

export function matchesDate(date: string, matcher: DateMatchers | undefined): boolean {
  if (matcher === undefined) return false;
  if (Array.isArray(matcher)) return (matcher as readonly DateMatcher[]).some((item) => matchesDate(date, item));
  const one = matcher as DateMatcher;
  if (typeof one === "string") return date === one;
  if (typeof one === "function") return one(date);
  if ("dayOfWeek" in one) return one.dayOfWeek.includes(weekday(date));
  if ("from" in one) return date >= one.from && date <= one.to;
  const { before, after } = one;
  if (before !== undefined && after !== undefined) {
    return before > after ? date > after && date < before : date < before || date > after;
  }
  if (before !== undefined) return date < before;
  return after !== undefined && date > after;
}

export interface Availability {
  disabled?: DateMatchers | undefined;
  booked?: DateMatchers | undefined;
  available?: DateMatchers | undefined;
}

export function isUnavailable(date: string, { disabled, booked, available }: Availability): boolean {
  return (
    matchesDate(date, disabled) ||
    matchesDate(date, booked) ||
    (available !== undefined && !matchesDate(date, available))
  );
}

/** 两端都算。 */
export function rangeHasUnavailable(from: string, to: string, rules: Availability): boolean {
  for (let day = ordinal(from), last = ordinal(to); day <= last; day++) {
    if (isUnavailable(fromOrdinal(day), rules)) return true;
  }
  return false;
}

/* ── 选择状态机 ── */

export interface PickRules extends Availability {
  required?: boolean | undefined;
  /** 范围最少晚数。 */
  min?: number | undefined;
  /** 范围最多晚数。 */
  max?: number | undefined;
}

export function toRange(value: CalendarValue | undefined): DateRange | null {
  if (!value) return null;
  return typeof value === "string" ? { from: value, to: value } : value;
}

export function pickSingle(value: CalendarValue, date: string, required = false): string | null {
  return value === date ? (required ? date : null) : date;
}

export interface RangePick {
  value: DateRange | null;
  /** 只定了起点。 */
  picking: boolean;
}

/**
 * 第一下开新范围,第二下定终点。终点不满足 `min`/`max` 或范围跨过不可用日时,
 * 从所点日期重新开始。
 */
export function pickRange(current: DateRange | null, picking: boolean, date: string, rules: PickRules = {}): RangePick {
  const { required = false, min = 0, max = 0 } = rules;
  if (!picking || !current) {
    if (current && current.from === date && current.to === date && !required) return { value: null, picking: false };
    return { value: { from: date }, picking: true };
  }
  const start = current.from;
  if (date === start && min > 0) {
    return required ? { value: { from: start }, picking: true } : { value: null, picking: false };
  }
  const from = date < start ? date : start;
  const to = date < start ? start : date;
  const nights = ordinal(to) - ordinal(from);
  if ((max > 0 && nights > max) || (min > 1 && nights < min) || rangeHasUnavailable(from, to, rules)) {
    return { value: { from: date }, picking: true };
  }
  return { value: { from, to }, picking: false };
}

export function sameValue(a: CalendarValue | undefined, b: CalendarValue | undefined): boolean {
  if (typeof a === "object" && a && typeof b === "object" && b) return a.from === b.from && a.to === b.to;
  return a === b;
}

/* ── 键盘移动 ── */

export interface MoveDateOptions extends Availability {
  weekStartsOn: number;
  shift?: boolean | undefined;
  rtl?: boolean | undefined;
  startMonth?: string | undefined;
  endMonth?: string | undefined;
}

/**
 * 导航键的目标日。目标不可用时沿同方向同步长继续找;越过 `startMonth`/`endMonth`
 * 停在边界。不是导航键返回 `null`;没有可去的日子返回原值。
 */
export function moveDate(date: string, key: string, options: MoveDateOptions): string | null {
  const { shift, rtl, weekStartsOn } = options;
  const arrow = (days: number, months: number) => {
    const sign = Math.sign(days || months);
    return shift
      ? (from: string) => addMonths(from, sign * (Math.abs(days) === 7 || Math.abs(months) === 12 ? 12 : 1))
      : (from: string) => addDays(from, days);
  };
  let step: (from: string) => string;
  /** Home/End 落到不可用日时往周内回找。 */
  let back = 0;
  switch (key) {
    case "ArrowLeft":
      step = arrow(rtl ? 1 : -1, 0);
      break;
    case "ArrowRight":
      step = arrow(rtl ? -1 : 1, 0);
      break;
    case "ArrowUp":
      step = arrow(-7, 0);
      break;
    case "ArrowDown":
      step = arrow(7, 0);
      break;
    case "PageUp":
      step = (from) => addMonths(from, shift ? -12 : -1);
      break;
    case "PageDown":
      step = (from) => addMonths(from, shift ? 12 : 1);
      break;
    case "Home":
      step = (from) => startOfWeek(from, weekStartsOn);
      back = 1;
      break;
    case "End":
      step = (from) => endOfWeek(from, weekStartsOn);
      back = -1;
      break;
    default:
      return null;
  }
  const min = options.startMonth && startOfMonth(options.startMonth);
  const max = options.endMonth && endOfMonth(options.endMonth);
  const clamp = (value: string) => (min && value < min ? min : max && value > max ? max : value);
  let target = clamp(step(date));
  // 上限只为防止匹配器把所有日期都排除时死循环。
  for (let i = 0; i < 732 && isUnavailable(target, options); i++) {
    const next = clamp(back ? addDays(target, back) : step(target));
    if (next === target || (back && next === date)) return date;
    target = next;
  }
  return isUnavailable(target, options) ? date : target;
}

/* ── locale ── */

interface WeekInfo {
  firstDay?: number;
  minimalDays?: number;
}

function weekInfo(locale: string): WeekInfo {
  const value = new Intl.Locale(locale) as Intl.Locale & { weekInfo?: WeekInfo; getWeekInfo?: () => WeekInfo };
  return value.getWeekInfo?.() ?? value.weekInfo ?? {};
}

export function localeWeekStart(locale: string): WeekStart {
  const first = weekInfo(locale).firstDay;
  if (first !== undefined) return (first % 7) as WeekStart;
  return locale === "en" || locale.endsWith("-US") ? 0 : 1;
}

/** 周数规则:周一起始按 ISO 8601,否则用 locale 自己的。 */
export function localeWeekNumber(date: string, weekStartsOn: number, locale: string): number {
  if (weekStartsOn === 1) return isoWeek(date);
  return weekNumber(date, weekStartsOn, weekInfo(locale).minimalDays ?? 1);
}

const formatters = new Map<string, Intl.DateTimeFormat>();

/** 按 UTC 格式化:日期本身不带时区。 */
export function dateFormatter(locale: string | undefined, options: Intl.DateTimeFormatOptions): Intl.DateTimeFormat {
  const key = `${locale ?? ""}|${JSON.stringify(options)}`;
  let formatter = formatters.get(key);
  if (!formatter) formatters.set(key, (formatter = new Intl.DateTimeFormat(locale, { ...options, timeZone: "UTC" })));
  return formatter;
}

export function toUTCDate(date: string): Date {
  return new Date(ordinal(date) * DAY);
}

export function monthTitle(month: string, locale = "en-US"): string {
  return dateFormatter(locale, { month: "long", year: "numeric" }).format(toUTCDate(month));
}

export interface WeekdayName {
  short: string;
  long: string;
}

export function weekdayNames(weekStartsOn: number, locale = "en-US"): WeekdayName[] {
  const short = dateFormatter(locale, { weekday: "short" });
  const long = dateFormatter(locale, { weekday: "long" });
  // 1970-01-04 是周日。
  return Array.from({ length: 7 }, (_, index) => {
    const date = new Date((3 + ((weekStartsOn + index) % 7)) * DAY);
    return { short: short.format(date).slice(0, 2), long: long.format(date) };
  });
}

/** 朗读用的完整日期;英语带序数后缀(`Wednesday, October 21st, 2026`)。 */
export function fullDateName(date: string, locale = "en-US"): string {
  const formatter = dateFormatter(locale, { weekday: "long", month: "long", day: "numeric", year: "numeric" });
  const value = toUTCDate(date);
  if (!locale.startsWith("en")) return formatter.format(value);
  const rules = new Intl.PluralRules("en", { type: "ordinal" }).select(value.getUTCDate());
  const suffix = rules === "one" ? "st" : rules === "two" ? "nd" : rules === "few" ? "rd" : "th";
  return formatter
    .formatToParts(value)
    .map((part) => (part.type === "day" ? `${part.value}${suffix}` : part.value))
    .join("");
}
