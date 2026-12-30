/**
 * DatePicker 的框架无关部分。日历用 Calendar,弹层用 `popover.ts`,样式在
 * `styles/date-picker.css`,手感记录在 `components/date-picker/craft.md`。
 *
 * 框架保存:`value`、`open`、`time`/`timeRange`、范围草稿、键入预览、弹层里的月份、
 * 打开着的时间列表。挑选结果用 `datePickerPick` 处理。
 *
 * ```
 * <div {...datePickerAttrs(...)}>                        ← datePickerBehavior(这个元素)
 *   <div data-part="highlight" aria-hidden="true" />
 *   [name: <input type="hidden" name={name} value={datePickerFormValue(...)} />]
 *   日期分段,不可键入:
 *     <button type="button" {...dateSegmentAttrs(...)}>
 *       [outline: <span data-part="icon"><svg>glyphs.calendar</svg></span>]
 *       <span data-part="sizer">{slots}<span data-part="value" data-placeholder>{label}</span></span>
 *     </button>
 *   可键入:
 *     <label {...dateSegmentAttrs({ typeable: true })}> [icon]
 *       <span data-part="sizer">{slots}<input {...dateInputAttrs(...)} /></span>   ← dateInputBehavior(input)
 *     </label>
 *   slots(fitLabel 时不渲染):<span data-part="measure" aria-hidden="true">
 *     逐个 dateLabelSlots:<span data-part="slot">逐项 <span>{text}</span></span></span>
 *     和 <span data-part="measure" aria-hidden="true">{placeholder}</span>
 *   [有时间时: <span data-part="separator" aria-hidden="true" />]
 *   逐个时间字段(time,或 start 与 end):
 *     <label {...timeSegmentAttrs(field)}>
 *       <span data-part="icon"><svg>glyphs.clock | glyphs.arrowRight</svg></span>
 *       <span data-part="sizer"><span data-part="measure" aria-hidden="true">逐个 timeSamples</span>
 *         <input {...timeInputAttrs(...)} />              ← timeFieldBehavior(input)
 *       </span>
 *       [end: <span data-part="duration">{formatDuration(...)}</span>]
 *     </label>
 *   [outline、clearable、有值(或退场中):
 *     <button type="button" {...dateClearAttrs()}><svg>glyphs.close</svg></button>]
 * </div>
 *
 * 日期弹层(portal,见 popover.ts),面板 class `zx-date-picker-popover`:
 *   <div data-part="layout">
 *     <Calendar />
 *     [范围且有预设: <div {...presetsAttrs()}>            ← presetsBehavior
 *        <div data-part="highlight" aria-hidden="true" />
 *        逐个 <button type="button" {...presetAttrs(preset, selected)}>{label}</button>
 *      </div>]
 *   </div>
 *
 * 时间弹层(portal,无遮挡层),面板 class `zx-date-picker-times`:
 *   <div data-part="viewport" data-zx-scroll-fade="y">
 *     <div {...timeListAttrs(...)}>                       ← timeListBehavior
 *       <div data-part="highlight" aria-hidden="true" />
 *       逐个 <div {...timeOptionAttrs(...)}><span data-part="time">{label}</span>
 *             [<span data-part="duration">{duration}</span>]</div>
 *     </div>
 *   </div>
 * ```
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { frame } from "../motion";
import * as highlight from "../primitives/highlight";
import { lastInput, trackModality } from "../primitives/modality";
import {
  addDays,
  dateFormatter,
  formatDate,
  parseDate,
  toRange,
  toUTCDate,
  weekday,
  type CalendarValue,
  type DateRange,
} from "./date";

export type HourCycle = 12 | 24;
export type TimeField = "time" | "start" | "end";

export interface TimeRange {
  start: string;
  end: string;
}

export interface DatePreset {
  label: string;
  range: { from: string; to: string };
}

/* ── 时间 ── */

const LAST_MINUTE = 23 * 60 + 59;
const TIME = /^(?:(\d{1,2})(?:[:.h](\d{2})?)?|(\d{1,2})(\d{2}))(a|am|p|pm)?$/;

export function minutesOf(time: string): number {
  return Number(time.slice(0, 2)) * 60 + Number(time.slice(3, 5));
}

export function timeOfMinutes(minutes: number): string {
  const value = Math.min(LAST_MINUTE, Math.max(0, minutes));
  return `${String(Math.floor(value / 60)).padStart(2, "0")}:${String(value % 60).padStart(2, "0")}`;
}

/** `930`、`11:30am`、`9pm`、`9h` 等;返回 `HH:mm`,认不出返回 `null`。 */
export function parseTime(text: string): string | null {
  const match = TIME.exec(text.toLowerCase().replace(/\s+/g, ""));
  if (!match) return null;
  let hour = Number(match[1] ?? match[3]);
  const minute = Number(match[2] ?? match[4] ?? 0);
  const suffix = match[5]?.[0];
  if (minute > 59) return null;
  if (suffix) {
    if (hour < 1 || hour > 12) return null;
    hour = (hour % 12) + (suffix === "p" ? 12 : 0);
  } else if (hour > 23) return null;
  return timeOfMinutes(hour * 60 + minute);
}

export function localeHourCycle(locale?: string): HourCycle {
  const resolved = new Intl.DateTimeFormat(locale, { hour: "numeric" }).resolvedOptions();
  return resolved.hourCycle === "h11" || resolved.hourCycle === "h12" ? 12 : 24;
}

export function formatTime(time: string, locale?: string, hourCycle = localeHourCycle(locale)): string {
  const options: Intl.DateTimeFormatOptions =
    hourCycle === 12
      ? { hour: "numeric", minute: "2-digit", hourCycle: "h12" }
      : { hour: "2-digit", minute: "2-digit", hourCycle: "h23" };
  return dateFormatter(locale, options).format(new Date(minutesOf(time) * 60_000));
}

/** 时间分段占位宽度用的样本:上下午各一个两位小时。 */
export function timeSamples(locale?: string, hourCycle?: HourCycle): string[] {
  return ["10:00", "22:00", "12:00", "00:00"].map((time) => formatTime(time, locale, hourCycle));
}

export function formatDuration(minutes: number): string {
  if (minutes < 60) return `${minutes}min`;
  const rest = minutes % 60;
  return rest ? `${Math.floor(minutes / 60)}h ${rest}min` : `${minutes / 60}h`;
}

export interface TimeSlot {
  time: string;
  /** 结束时间列表里相对开始的分钟数。 */
  duration?: number;
}

const stepOf = (step: number) => Math.max(1, Math.round(step));

export function timeSlots(step = 15): TimeSlot[] {
  const size = stepOf(step);
  const slots: TimeSlot[] = [];
  for (let minute = 0; minute <= LAST_MINUTE; minute += size) slots.push({ time: timeOfMinutes(minute) });
  return slots;
}

/** 结束时间:从 `start + step` 起到 23:59;没有开始时间时以向下取整到 step 的当前时间为基准。 */
export function endSlots(start: string | null, step: number, now: string): TimeSlot[] {
  const size = stepOf(step);
  const base = start ? minutesOf(start) : Math.floor(minutesOf(now) / size) * size;
  const slots: TimeSlot[] = [];
  for (let minute = base + size; minute <= LAST_MINUTE; minute += size) {
    slots.push({ time: timeOfMinutes(minute), duration: minute - base });
  }
  if (slots.length === 0) slots.push({ time: "23:59", duration: LAST_MINUTE - base });
  return slots;
}

export function nearestSlot(slots: readonly TimeSlot[], time: string): number {
  const target = minutesOf(time);
  let best = 0;
  for (let i = 1; i < slots.length; i++) {
    if (Math.abs(minutesOf((slots[i] as TimeSlot).time) - target) < Math.abs(minutesOf((slots[best] as TimeSlot).time) - target)) {
      best = i;
    }
  }
  return best;
}

/** 改开始时间保持时长;先选结束时间时开始取它前一小时;结束不晚于开始则忽略(返回原值)。 */
export function setTimeRange(range: TimeRange | null, field: "start" | "end", time: string): TimeRange | null {
  const minutes = minutesOf(time);
  if (field === "start") {
    const length = range?.end && range.start ? minutesOf(range.end) - minutesOf(range.start) : 60;
    return { start: time, end: timeOfMinutes(minutes + length) };
  }
  const start = range?.start ? minutesOf(range.start) : Math.max(0, minutes - 60);
  return minutes > start ? { start: timeOfMinutes(start), end: time } : range;
}

/* ── 日期标签 ── */

const labelOptions = (withYear: boolean): Intl.DateTimeFormatOptions => ({
  weekday: "short",
  month: "short",
  day: "numeric",
  ...(withYear && { year: "numeric" }),
});

function labelParts(date: string, locale: string | undefined, withYear: boolean): Intl.DateTimeFormatPart[] {
  const parts = dateFormatter(locale, labelOptions(withYear)).formatToParts(toUTCDate(date));
  // 去掉星期后的逗号。
  return parts.map((part, index) =>
    part.type === "literal" && parts[index - 1]?.type === "weekday" ? { ...part, value: part.value.replace(",", "") } : part,
  );
}

function dayLabel(date: string, locale: string | undefined, withYear: boolean): string {
  return labelParts(date, locale, withYear)
    .map((part) => part.value)
    .join("");
}

export interface DateLabelOptions {
  value: CalendarValue | undefined;
  today: string;
  locale?: string | undefined;
}

/** `Wed Oct 21`、`Oct 21 → Oct 24`;不在当前年时带年;没有值返回 `null`。 */
export function formatDateLabel({ value, today, locale }: DateLabelOptions): string | null {
  if (!value) return null;
  const year = today.slice(0, 4);
  if (typeof value === "string") return dayLabel(value, locale, !value.startsWith(year));
  const { from, to } = value;
  const withYear = !from.startsWith(year) || (!!to && !to.startsWith(year));
  const format = dateFormatter(locale, { month: "short", day: "numeric", ...(withYear && { year: "numeric" }) });
  const text = (date: string) => format.format(toUTCDate(date));
  return to ? `${text(from)} → ${text(to)}` : `${text(from)} →`;
}

/**
 * 固定宽度用的占位:每一段是一叠候选文字,叠在一格里由最宽的撑开
 * (所有星期名、所有月名、两位日,其余照写)。
 */
export function dateLabelSlots({ value, today, locale }: DateLabelOptions, range: boolean): string[][] {
  const year = today.slice(0, 4);
  const current = toRange(value);
  const withYear = !!current && (!current.from.startsWith(year) || (!!current.to && !current.to.startsWith(year)));
  const stacks = (date: string): string[][] => {
    const parts: Intl.DateTimeFormatPart[] = range
      ? dateFormatter(locale, { month: "short", day: "numeric", ...(withYear && { year: "numeric" }) }).formatToParts(toUTCDate(date))
      : labelParts(date, locale, withYear);
    return parts.map((part) => {
      if (part.type === "weekday") {
        return Array.from({ length: 7 }, (_, day) => labelParts(addDays(date, day), locale, false).find((p) => p.type === "weekday")?.value ?? "");
      }
      if (part.type === "month") {
        const month = dateFormatter(locale, { month: "short", day: "numeric" });
        return Array.from(
          { length: 12 },
          (_, index) => month.formatToParts(toUTCDate(formatDate(2000, index + 1, 1))).find((p) => p.type === "month")?.value ?? "",
        );
      }
      return [part.type === "day" ? "00" : part.value];
    });
  };
  const one = stacks(today);
  return range ? [...one, [" → "], ...one] : one;
}

/* ── 手动输入 ── */

export interface ParseDateOptions {
  today: string;
  locale?: string | undefined;
}

const RELATIVE: Record<string, number> = { yesterday: -1, today: 0, tomorrow: 1 };

function monthOrder(locale: string | undefined): "md" | "dm" {
  const parts = dateFormatter(locale, { month: "numeric", day: "numeric" }).formatToParts(toUTCDate("2000-12-31"));
  return parts.findIndex((part) => part.type === "month") < parts.findIndex((part) => part.type === "day") ? "md" : "dm";
}

function names(locale: string | undefined, key: "month" | "weekday", count: number): string[][] {
  return (["long", "short"] as const).map((width) => {
    const format = dateFormatter(locale, { [key]: width });
    return Array.from({ length: count }, (_, index) =>
      format
        .format(toUTCDate(key === "month" ? formatDate(2000, index + 1, 1) : addDays("2000-01-02", index)))
        .toLowerCase()
        .replace(/\.$/, ""),
    );
  });
}

/** 名字前至少 3 个字母对得上时返回序号。 */
function nameIndex(word: string, locale: string | undefined, key: "month" | "weekday"): number {
  const count = key === "month" ? 12 : 7;
  for (const list of [...names(locale, key, count), ...names("en-US", key, count)]) {
    // 整个缩写对得上不限长度(德语 `Mi`),前缀匹配至少 3 个字母。
    const exact = list.indexOf(word);
    const index = exact >= 0 || word.length < 3 ? exact : list.findIndex((name) => name.startsWith(word));
    if (index >= 0) return index;
  }
  return -1;
}

/** 解析一天;不存在的日期或认不出的写法返回 `null`。 */
export function parseDateInput(text: string, { today, locale }: ParseDateOptions): string | null {
  const input = text.toLowerCase().replace(/,/g, " ").replace(/\s+/g, " ").trim();
  const relative = RELATIVE[input];
  if (relative !== undefined) return addDays(today, relative);
  const thisYear = Number(today.slice(0, 4));
  const build = (year: number, month: number, day: number) => {
    const date = formatDate(year, month, day);
    return parseDate(date) ? date : null;
  };
  let match = /^(\d{4})-(\d{1,2})-(\d{1,2})$/.exec(input);
  if (match) return build(Number(match[1]), Number(match[2]), Number(match[3]));
  match = /^(\d{1,2})[/.](\d{1,2})(?:[/.](\d{4}|\d{2}))?$/.exec(input);
  if (match) {
    const [first, second] = [Number(match[1]), Number(match[2])];
    const [month, day] = monthOrder(locale) === "md" ? [first, second] : [second, first];
    const year = match[3] ? Number(match[3]) + (match[3].length === 2 ? 2000 : 0) : thisYear;
    return build(year, month, day);
  }
  let month = 0;
  let day = 0;
  let year = 0;
  for (const word of input.split(" ")) {
    const number = /^(\d{1,2})(?:st|nd|rd|th|\.)?$/.exec(word);
    if (number && !day) day = Number(number[1]);
    else if (/^\d{4}$/.test(word) && !year) year = Number(word);
    else {
      const clean = word.replace(/\.$/, "");
      const found = month ? -1 : nameIndex(clean, locale, "month");
      if (found >= 0) month = found + 1;
      else if (nameIndex(clean, locale, "weekday") < 0) return null;
    }
  }
  return month && day ? build(year || thisYear, month, day) : null;
}

/** 两天用 `→ -> – — to` 或两侧带空格的 `-` 分隔,顺序任意;只写一天是单日范围。 */
export function parseRangeInput(text: string, options: ParseDateOptions): { from: string; to: string } | null {
  const parts = text.split(/→|->|–|—|\bto\b|\s-\s/i).map((part) => part.trim());
  if (parts.length > 2) return null;
  const from = parseDateInput(parts[0] as string, options);
  const to = parts.length === 2 ? parseDateInput(parts[1] as string, options) : from;
  if (!from || !to) return null;
  return from <= to ? { from, to } : { from: to, to: from };
}

/** 随表单提交的 ISO 8601 值;不完整时为空串。 */
export function datePickerFormValue(value: CalendarValue, time?: string | null, range?: TimeRange | null): string {
  if (!value) return "";
  if (typeof value !== "string") return value.to ? `${value.from}/${value.to}` : "";
  if (time !== undefined) return time ? `${value}T${time}` : "";
  if (range !== undefined) return range ? `${value}T${range.start}/${value}T${range.end}` : "";
  return value;
}

/* ── 挑选 ── */

export interface DatePick {
  /** 范围只定了起点时的草稿。 */
  draft: DateRange | null;
  /** 有它才回调使用者。 */
  emit?: { value: CalendarValue };
  /** 停一下再关闭弹层。 */
  close: boolean;
}

/** 日历这次报值是 `Esc` 放弃拾取(值恢复原样)。在 `onValueChange` 里同步调用。 */
export function calendarRestoring(panel: Element | null): boolean {
  return !!panel?.querySelector(".zx-calendar[data-restoring]");
}

/** 日历报上来的新值在选择器里意味着什么。 */
export function datePickerPick(next: CalendarValue, restoring: boolean): DatePick {
  if (restoring) return { draft: null, close: false };
  if (typeof next === "string") return { draft: null, emit: { value: next }, close: true };
  if (next === null) return { draft: null, emit: { value: null }, close: false };
  if (next.to === undefined) return { draft: next, close: false };
  return { draft: null, emit: { value: next }, close: true };
}

/** 范围弹层在打开时决定并排还是堆叠。 */
export function datePickerOrientation(
  cellSize: number,
  weekNumbers: boolean,
  presets: boolean,
  months: number,
): "horizontal" | "vertical" {
  const needed = (7 + (weekNumbers ? 0.75 : 0)) * cellSize * months + 48 + (presets ? 152 : 0);
  return window.innerWidth - 16 >= needed ? "horizontal" : "vertical";
}

export function presetSelected(preset: DatePreset, value: CalendarValue): boolean {
  return !!value && typeof value !== "string" && value.from === preset.range.from && value.to === preset.range.to;
}

/** 下一个周六到周日;今天是周六就从今天起。 */
export function weekendRange(today: string): { from: string; to: string } {
  const from = addDays(today, (6 - weekday(today) + 7) % 7);
  return { from, to: addDays(from, 1) };
}

/* ── 属性 ── */

export interface DatePickerAttrsOptions {
  variant?: "outline" | "ghost" | undefined;
  size?: "default" | "compact" | undefined;
  disabled?: boolean | undefined;
  "aria-label"?: string | undefined;
}

export function datePickerAttrs(options: DatePickerAttrsOptions): Attrs {
  return {
    class: "zx-date-picker",
    role: "group",
    "aria-label": options["aria-label"],
    "aria-disabled": options.disabled ? "true" : undefined,
    "data-variant": options.variant ?? "outline",
    "data-zx-size": options.size,
    "data-disabled": flag(options.disabled),
  };
}

export interface DateSegmentAttrsOptions {
  id: string;
  open: boolean;
  typeable?: boolean | undefined;
  disabled?: boolean | undefined;
  "aria-label"?: string | undefined;
  /** 使用者给了 `id`,会自己配 `<label for>`。 */
  labelled?: boolean | undefined;
}

export function dateSegmentAttrs({ id, open, typeable, disabled, ...rest }: DateSegmentAttrsOptions): Attrs {
  const base: Attrs = {
    "data-part": "segment",
    "data-kind": "date",
    "data-zx-item": "",
    "data-open": flag(open),
    "data-disabled": flag(disabled),
  };
  if (typeable) return base;
  return {
    ...base,
    id,
    ...(disabled && { disabled: true }),
    "aria-haspopup": "dialog",
    "aria-expanded": String(open),
    "aria-label": rest["aria-label"],
  };
}

export function dateInputAttrs({ id, open, disabled, labelled, ...rest }: DateSegmentAttrsOptions): Attrs {
  return {
    id,
    role: "combobox",
    ...(disabled && { disabled: true }),
    "data-part": "input",
    "aria-haspopup": "dialog",
    "aria-expanded": String(open),
    "aria-label": rest["aria-label"] ?? (labelled ? undefined : "Date"),
  };
}

export function timeSegmentAttrs(field: TimeField): Attrs {
  return { "data-part": "segment", "data-kind": "time", "data-field": field, "data-zx-item": "" };
}

const timeNames: Record<TimeField, string> = { time: "Time", start: "Start time", end: "End time" };
export const timePlaceholders: Record<TimeField, string> = { time: "Time", start: "Start", end: "End" };

export function timeInputAttrs({ field, open, listId, disabled }: { field: TimeField; open: boolean; listId: string; disabled?: boolean | undefined }): Attrs {
  return {
    role: "combobox",
    ...(disabled && { disabled: true }),
    "data-part": "input",
    "aria-label": timeNames[field],
    "aria-expanded": String(open),
    "aria-controls": open ? listId : undefined,
    "aria-autocomplete": "list",
  };
}

export function dateClearAttrs(): Attrs {
  return { "data-part": "clear", "data-zx-item": "", "aria-label": "Clear" };
}

export function presetsAttrs(): Attrs {
  return { role: "group", "data-part": "presets", "aria-label": "Presets" };
}

export function presetAttrs(preset: DatePreset, selected: boolean): Attrs {
  return {
    "data-part": "preset",
    "data-zx-item": "",
    "data-from": preset.range.from,
    "data-to": preset.range.to,
    "data-active": flag(selected),
    "aria-pressed": String(selected),
  };
}

export function timeListAttrs({ id, field, withDuration }: { id: string; field: TimeField; withDuration: boolean }): Attrs {
  return { id, role: "listbox", "data-part": "list", "aria-label": timeNames[field], "data-duration": flag(withDuration) };
}

export function timeOptionAttrs(listId: string, slot: TimeSlot, selected: boolean): Attrs {
  return {
    id: `${listId}-${slot.time.replace(":", "")}`,
    role: "option",
    "data-part": "option",
    "data-zx-item": "",
    "data-time": slot.time,
    "data-current": flag(selected),
    "aria-selected": String(selected),
  };
}

/* ── 行为 ── */

export interface DatePickerBehaviorOptions {
  open: boolean;
  disabled?: boolean | undefined;
  onOpenChange: (open: boolean) => void;
  onClear: () => void;
}

export interface DatePickerHandle extends Behavior<DatePickerBehaviorOptions> {
  /** 选完后停 200ms 让人看到落点再关;期间任何开合操作取消它。 */
  closeSoon(): void;
}

const CLOSE_HOLD = 200;

/** 整组:分段高亮、触发器开合、清除、单行放不下时换两行。 */
export function datePickerBehavior(root: HTMLElement, initial: DatePickerBehaviorOptions): DatePickerHandle {
  let options = initial;
  let timer: number | undefined;
  /** 单行状态下量到的内容宽。 */
  let single = 0;
  let cancelLayout: (() => void) | null = null;
  const events = new AbortController();
  const listen = { signal: events.signal };
  const hoverOptions = (): highlight.HighlightOptions => ({ axis: "xy", gapClick: false, isSelected: () => false });
  const hover = highlight.behavior(root, hoverOptions());

  function layout(): void {
    cancelLayout = null;
    if (!root.querySelector(":scope > [data-kind='time']")) {
      root.removeAttribute("data-rows");
      return;
    }
    if (!root.hasAttribute("data-rows")) single = root.scrollWidth;
    // 可用宽是父元素的内容宽;`scrollWidth` 不含根自己的边框。
    const parent = root.parentElement;
    let available = single;
    if (parent) {
      const style = getComputedStyle(parent);
      available = parent.clientWidth - parseFloat(style.paddingInlineStart) - parseFloat(style.paddingInlineEnd);
    }
    root.toggleAttribute("data-rows", single + root.offsetWidth - root.clientWidth - available > 0.5);
  }
  const schedule = () => (cancelLayout ??= frame(layout));
  const resize = new ResizeObserver(schedule);
  if (root.parentElement) resize.observe(root.parentElement);
  schedule();

  root.addEventListener(
    "click",
    (event) => {
      if (options.disabled) return;
      const target = event.target as Element;
      if (target.closest("[data-part='clear']")) {
        clearTimeout(timer);
        // 按钮随后卸载,焦点先交回日期触发器;输入框拿到焦点本会打开日历。
        const field = root.querySelector<HTMLElement>("[data-kind='date']:is(button), [data-kind='date'] input");
        if (field) quietFocusTarget(field).focus({ preventScroll: true });
        options.onClear();
      } else if (target.closest("button[data-kind='date']")) {
        clearTimeout(timer);
        options.onOpenChange(!options.open);
      }
    },
    listen,
  );

  return {
    closeSoon() {
      clearTimeout(timer);
      timer = window.setTimeout(() => options.onOpenChange(false), CLOSE_HOLD);
    },
    update(next) {
      if (next.open !== options.open) clearTimeout(timer);
      options = next;
      hover.update(hoverOptions());
      schedule();
    },
    destroy() {
      clearTimeout(timer);
      events.abort();
      resize.disconnect();
      cancelLayout?.();
      hover.destroy();
    },
  };
}

/** 紧接着的这一次聚焦是程序还焦点,不打开日历。 */
export function quietFocusTarget(element: HTMLElement): HTMLElement {
  element.setAttribute("data-silent-focus", "");
  queueMicrotask(() => element.removeAttribute("data-silent-focus"));
  return element;
}

export interface DateInputOptions {
  /** 没在编辑时显示的文字。 */
  text: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** 边输边解析:给日历预览。 */
  onDraft: (text: string | null) => void;
  /** 空串表示清空。 */
  onCommit: (text: string) => void;
  /** 弹层面板:焦点移进去不算离开字段。 */
  popup: () => Element | null | undefined;
}

const DISCARD = "zx-date-discard";

/**
 * 在日历里点选之后调用:丢掉还没提交的输入文字。点的是当前值或范围起点时 `text` 不变,
 * 单靠 `update` 认不出来,留着的草稿会在弹层关闭时覆盖点选结果。
 */
export function discardDateDraft(input: HTMLInputElement | null | undefined): void {
  input?.dispatchEvent(new Event(DISCARD));
}

export function dateInputBehavior(input: HTMLInputElement, initial: DateInputOptions): Behavior<DateInputOptions> {
  trackModality();
  let options = initial;
  let dirty = false;
  const events = new AbortController();
  const listen = { signal: events.signal };

  function reset(): void {
    dirty = false;
    input.value = options.text;
    input.removeAttribute("data-draft");
    options.onDraft(null);
  }
  function commit(): void {
    if (!dirty) return;
    const text = input.value.trim();
    dirty = false;
    input.removeAttribute("data-draft");
    options.onDraft(null);
    options.onCommit(text);
    input.value = options.text;
  }

  input.value = options.text;
  input.addEventListener(
    DISCARD,
    () => {
      dirty = false;
      input.removeAttribute("data-draft");
      input.value = options.text;
    },
    listen,
  );
  input.addEventListener(
    "focus",
    () => {
      input.toggleAttribute("data-keyboard", lastInput() === "keyboard");
      input.select();
      if (!input.hasAttribute("data-silent-focus")) options.onOpenChange(true);
    },
    listen,
  );
  input.addEventListener("click", () => options.onOpenChange(true), listen);
  keepFocusOnPress(input, events.signal);
  input.addEventListener(
    "input",
    () => {
      dirty = true;
      input.setAttribute("data-draft", "");
      options.onDraft(input.value);
      options.onOpenChange(true);
    },
    listen,
  );
  input.addEventListener(
    "keydown",
    (event) => {
      if (event.key === "Enter") {
        event.preventDefault();
        commit();
        options.onOpenChange(false);
      } else if (event.key === "Escape" && (options.open || dirty)) {
        event.preventDefault();
        event.stopPropagation();
        reset();
        options.onOpenChange(false);
      }
    },
    listen,
  );
  input.addEventListener(
    "blur",
    (event) => {
      if (!options.popup()?.contains(event.relatedTarget as Node | null)) commit();
    },
    listen,
  );

  return {
    update(next) {
      const previous = options;
      options = next;
      // 焦点进了日历时草稿保留,弹层关上才提交。
      if (dirty && previous.open && !next.open) commit();
      // 在日历里点选会换掉值:草稿作废。
      else if (!dirty || next.text !== previous.text) {
        dirty = false;
        input.removeAttribute("data-draft");
        if (input.value !== next.text) input.value = next.text;
      }
    },
    destroy: () => events.abort(),
  };
}

/** 按在字段自己的图标、内边距、时长上不算离开输入框。 */
function keepFocusOnPress(input: HTMLInputElement, signal: AbortSignal): void {
  input.closest<HTMLElement>("[data-part='segment']")?.addEventListener(
    "mousedown",
    (event) => {
      if (event.target !== input && document.activeElement === input) event.preventDefault();
    },
    { signal },
  );
}

export interface TimeFieldOptions {
  value: string | null;
  /** `value` 格式化后的文字,空串表示没有。 */
  text: string;
  open: boolean;
  /** 结束时间里不晚于它的值丢弃。 */
  after?: string | null | undefined;
  onOpenChange: (open: boolean) => void;
  onCommit: (time: string) => void;
  /** 打开着的列表。 */
  list: () => HTMLElement | null | undefined;
}

export function timeFieldBehavior(input: HTMLInputElement, initial: TimeFieldOptions): Behavior<TimeFieldOptions> {
  let options = initial;
  let dirty = false;
  let active: HTMLElement | null = null;
  const events = new AbortController();
  const listen = { signal: events.signal };
  const rows = () => [...(options.list()?.querySelectorAll<HTMLElement>("[data-part='option']") ?? [])];

  function point(row: HTMLElement | null, mode: "nearest" | "center"): void {
    active = row;
    const list = options.list();
    if (!list) return;
    list.dispatchEvent(new CustomEvent("zx-time-active", { detail: row }));
    if (!row) {
      input.removeAttribute("aria-activedescendant");
      return;
    }
    input.setAttribute("aria-activedescendant", row.id);
    const viewport = list.parentElement as HTMLElement;
    if (mode === "center") viewport.scrollTop = row.offsetTop - (viewport.clientHeight - row.offsetHeight) / 2;
    else if (row.offsetTop - 4 < viewport.scrollTop) viewport.scrollTop = row.offsetTop - 4;
    else if (row.offsetTop + row.offsetHeight + 4 > viewport.scrollTop + viewport.clientHeight) {
      viewport.scrollTop = row.offsetTop + row.offsetHeight + 4 - viewport.clientHeight;
    }
  }

  function settle(): void {
    dirty = false;
    input.removeAttribute("data-draft");
    input.value = options.text;
  }

  function commit(time: string | null | undefined): void {
    if (time && !(options.after && time <= options.after)) options.onCommit(time);
    settle();
  }

  function close(): void {
    active = null;
    input.removeAttribute("aria-activedescendant");
    if (options.open) options.onOpenChange(false);
  }

  const open = () => {
    if (!options.open) options.onOpenChange(true);
  };

  input.value = options.text;
  input.addEventListener(
    "focus",
    () => {
      input.toggleAttribute("data-keyboard", lastInput() === "keyboard");
      input.select();
      open();
    },
    listen,
  );
  input.addEventListener("click", open, listen);
  keepFocusOnPress(input, events.signal);
  /** 高亮停在离草稿最近的一行;没有可解析的草稿时停在打开时居中的那一行。 */
  function locate(fallback: HTMLElement | null): void {
    const time = dirty ? parseTime(input.value) : null;
    const all = rows();
    const row = time ? all[nearestSlot(all.map((each) => ({ time: each.dataset.time as string })), time)] : fallback;
    if (row) point(row, "center");
  }
  // 列表挂载、排好版之后。
  document.addEventListener(
    "zx-time-ready",
    (event) => {
      if (event.target === options.list()) locate((event as CustomEvent<HTMLElement>).detail);
    },
    listen,
  );
  // 指针悬停的行就是回车要提交的行。
  document.addEventListener(
    "pointermove",
    (event) => {
      const row = (event.target as Element).closest?.<HTMLElement>("[data-part='option']");
      if (!row || row === active || !options.list()?.contains(row)) return;
      active = row;
      input.setAttribute("aria-activedescendant", row.id);
    },
    listen,
  );
  input.addEventListener(
    "input",
    () => {
      dirty = true;
      input.setAttribute("data-draft", "");
      open();
      locate(null);
    },
    listen,
  );
  input.addEventListener(
    "keydown",
    (event) => {
      if (event.key === "ArrowDown" || event.key === "ArrowUp") {
        event.preventDefault();
        if (!options.open) return open();
        const all = rows();
        const from = active ? all.indexOf(active) : all.findIndex((row) => row.hasAttribute("data-current"));
        const next = all[Math.min(all.length - 1, Math.max(0, from + (event.key === "ArrowDown" ? 1 : -1)))];
        if (!next) return;
        point(next, "nearest");
        input.value = next.querySelector("[data-part='time']")?.textContent ?? input.value;
        dirty = true;
        input.setAttribute("data-draft", "");
        input.select();
      } else if (event.key === "Enter") {
        event.preventDefault();
        commit((dirty ? parseTime(input.value) : null) ?? active?.dataset.time);
        close();
      } else if (event.key === "Escape" && (options.open || dirty)) {
        event.preventDefault();
        event.stopPropagation();
        settle();
        close();
      }
    },
    listen,
  );
  input.addEventListener(
    "blur",
    (event) => {
      if (options.list()?.contains(event.relatedTarget as Node | null)) return;
      commit(dirty ? parseTime(input.value) : null);
      close();
    },
    listen,
  );
  // 点列表:阻止默认,焦点留在输入框(行间空隙和内边距也一样)。
  const press = (event: Event) => {
    const list = options.list();
    const target = event.target as Element;
    if (!list?.parentElement?.contains(target)) return;
    event.preventDefault();
    if (event.type !== "click") return;
    const row = target.closest<HTMLElement>("[data-part='option']");
    if (!row) return;
    commit(row.dataset.time);
    close();
  };
  document.addEventListener("mousedown", press, listen);
  document.addEventListener("click", press, listen);

  return {
    update(next) {
      options = next;
      if (!dirty) input.value = next.text;
      if (!next.open) active = null;
    },
    destroy: () => events.abort(),
  };
}

export interface TimeListOptions {
  /** 打开时滚到正中的行:当前值,没有则最接近它的后备时间。 */
  target: string;
}

export function timeListBehavior(list: HTMLElement, initial: TimeListOptions): Behavior<TimeListOptions> {
  let options = initial;
  const hover = highlight.behavior(list, { isSelected: () => false, followScroll: true });
  let cancel: (() => void) | null = null;
  let tries = 30;
  const events = new AbortController();

  function center(): void {
    const viewport = list.parentElement as HTMLElement;
    const all = [...list.querySelectorAll<HTMLElement>("[data-part='option']")];
    const index = nearestSlot(all.map((row) => ({ time: row.dataset.time as string })), options.target);
    const row = all[index];
    // 弹层还没排版时逐帧重试。
    if (!row || viewport.clientHeight === 0) {
      if (tries-- > 0) cancel = frame(center);
      return;
    }
    viewport.scrollTop = row.offsetTop - (viewport.clientHeight - row.offsetHeight) / 2;
    list.dispatchEvent(new CustomEvent("zx-time-ready", { bubbles: true, detail: row }));
  }
  cancel = frame(center);
  list.addEventListener("zx-time-active", (event) => hover.setActive((event as CustomEvent<HTMLElement | null>).detail), {
    signal: events.signal,
  });

  return {
    update(next) {
      options = next;
    },
    destroy() {
      events.abort();
      cancel?.();
      hover.destroy();
    },
  };
}

export interface PresetsOptions {
  onPick: (range: { from: string; to: string }) => void;
}

export function presetsBehavior(root: HTMLElement, initial: PresetsOptions): Behavior<PresetsOptions> {
  let options = initial;
  const hover = highlight.behavior(root, { axis: "xy", isSelected: () => false });
  const events = new AbortController();
  root.addEventListener(
    "click",
    (event) => {
      const button = (event.target as Element).closest<HTMLElement>("[data-part='preset']");
      if (button?.dataset.from && button.dataset.to) options.onPick({ from: button.dataset.from, to: button.dataset.to });
    },
    { signal: events.signal },
  );
  return {
    update(next) {
      options = next;
    },
    destroy() {
      events.abort();
      hover.destroy();
    },
  };
}
