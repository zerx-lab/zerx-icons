/**
 * Calendar 的框架无关部分。日期运算在 `date.ts`,样式在 `styles/calendar.css`,
 * 手感记录在 `components/calendar/craft.md`。
 *
 * 框架保存三样状态:`value`、`month`(首个显示月的 1 日)、`view`(指针与拾取的瞬时状态,
 * 由行为上报)。`calendarModel(options)` 由它们算出每一格要写的属性,框架照着渲染;
 * 点击、键盘、悬停、换月动画全在 `calendarBehavior` 里。
 *
 * ```
 * <div {...model.root}>                                  ← calendarBehavior(这个元素)
 *   <div data-part="nav">                                [hideNavigation 时不渲染]
 *     <div data-part="nav-highlight" aria-hidden="true" />
 *     逐个方向(prev、next):Tooltip(TooltipGroup,200ms)> Button variant="ghost" size="icon"
 *       {...calendarNavAttrs(direction, disabled)},子节点 <svg>glyphs.chevronRight</svg>
 *   </div>
 *   <div data-part="months">
 *     <div data-part="highlight" aria-hidden="true" />
 *     <div data-part="inner-ring" aria-hidden="true" />
 *     <div data-part="focus-ring" aria-hidden="true" />
 *     <div data-part="sticky-weekdays" aria-hidden="true">
 *       [<span data-part="week-number" />]  逐个 <span data-part="weekday">{short}</span>
 *     </div>
 *     逐月:
 *     <div data-part="month">
 *       <div data-part="caption">
 *         <div key={month} data-part="title" role="status" aria-live="polite" data-month={month}>{title}</div>
 *       </div>
 *       <div data-part="clip">
 *         <div key={month} {...monthGridAttrs(model, month)}>
 *           <div role="row" data-part="weekdays">
 *             [<span role="columnheader" data-part="week-number" aria-label="Week Number" />]
 *             逐个 <span role="columnheader" data-part="weekday" aria-label={long}>{short}</span>
 *           </div>
 *           <div role="rowgroup" data-part="body">
 *             逐周 <div role="row" data-part="week">
 *               [<span role="rowheader" data-part="week-number">{week.number}</span>]
 *               逐日 <div {...day.cell}>
 *                 [day.ghost: <span {...day.ghost} />]
 *                 [day.band:  <span {...day.band} />]
 *                 [day.button: <button {...day.button}>
 *                     <span data-part="number">{day.day}</span>
 *                     [<span data-part="detail" id={day.detailId} data-tone={tone}>{text}</span>]
 *                   </button>]
 *               </div>
 *             </div>
 *           </div>
 *         </div>
 *       </div>
 *     </div>
 *   </div>
 * </div>
 * ```
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { animate, current, forget, frame, reducedMotion } from "../motion";
import { spring } from "../tokens";
import { offsetRect, type Rect } from "../primitives/dom";
import * as highlight from "../primitives/highlight";
import { lastInput, trackModality } from "../primitives/modality";
import * as press from "../primitives/press";
import {
  addDays,
  addMonths,
  fullDateName,
  isUnavailable,
  localeWeekNumber,
  localeWeekStart,
  matchesDate,
  moveDate,
  monthTitle,
  monthWeeks,
  monthsBetween,
  pickRange,
  pickSingle,
  rangeHasUnavailable,
  sameMonth,
  sameValue,
  startOfMonth,
  toRange,
  weekdayNames,
  type CalendarValue,
  type DateMatchers,
  type DateRange,
  type PickRules,
  type WeekStart,
  type WeekdayName,
} from "./date";

export type { CalendarValue, DateMatcher, DateMatchers, DateRange, WeekStart } from "./date";

export type CalendarMode = "single" | "range";
export type CalendarOrientation = "auto" | "horizontal" | "vertical";
export type DayDetail = string | { text: string; tone: "muted" | "success" | "destructive" } | null | undefined;

export interface CalendarOptions extends PickRules {
  mode?: CalendarMode | undefined;
  booked?: DateMatchers | undefined;
  available?: DateMatchers | undefined;
  disabled?: DateMatchers | undefined;
  dayDetail?: ((date: string) => DayDetail) | undefined;
  numberOfMonths?: 1 | 2 | undefined;
  orientation?: CalendarOrientation | undefined;
  cellSize?: number | undefined;
  fill?: boolean | undefined;
  showWeekNumber?: boolean | undefined;
  showOutsideDays?: boolean | undefined;
  weekStartsOn?: WeekStart | undefined;
  locale?: string | undefined;
  today?: string | undefined;
  startMonth?: string | undefined;
  endMonth?: string | undefined;
  autoFocus?: boolean | undefined;
  hideNavigation?: boolean | undefined;
  size?: "default" | "compact" | undefined;
}

/** 行为上报、框架保存的瞬时状态。 */
export interface CalendarView {
  /** 范围只定了起点。 */
  picking: boolean;
  /** 拾取中高亮所在的日期。 */
  preview: string | null;
  /** 键盘移动到的日期,决定 Tab 停靠点。 */
  focus: string | null;
  /** 被替换、正在淡出的旧范围。 */
  ghost: DateRange | null;
}

export const initialCalendarView: CalendarView = { picking: false, preview: null, focus: null, ghost: null };

export interface CalendarModelInput extends CalendarOptions {
  id: string;
  value: CalendarValue;
  month: string;
  view: CalendarView;
  today: string;
}

export interface CalendarDayModel {
  date: string;
  day: number;
  cell: Attrs;
  band: Attrs | null;
  ghost: Attrs | null;
  /** 邻月占位(不显示)时为 `null`。 */
  button: Attrs | null;
  detail: { text: string; tone: "muted" | "success" | "destructive" } | null;
  detailId: string;
}

export interface CalendarMonthModel {
  month: string;
  title: string;
  weeks: { key: string; number: number; days: CalendarDayModel[] }[];
}

export interface CalendarModel {
  root: Attrs & { style: Record<string, string> };
  months: CalendarMonthModel[];
  weekdays: WeekdayName[];
  previousDisabled: boolean;
  nextDisabled: boolean;
  range: boolean;
}

/** 首个显示月:受控值、默认值或今天所在月,夹在 `startMonth`/`endMonth` 内。 */
export function calendarMonth(month: string, { startMonth, endMonth, numberOfMonths = 1 }: CalendarOptions): string {
  let result = startOfMonth(month);
  if (endMonth) {
    const last = addMonths(startOfMonth(endMonth), 1 - numberOfMonths);
    if (result > last) result = last;
  }
  if (startMonth && result < startOfMonth(startMonth)) result = startOfMonth(startMonth);
  return result;
}

const details = new WeakMap<(date: string) => DayDetail, Map<string, CalendarDayModel["detail"]>>();

function detailOf(date: string, dayDetail: CalendarOptions["dayDetail"]): CalendarDayModel["detail"] {
  if (!dayDetail) return null;
  let cache = details.get(dayDetail);
  if (!cache) details.set(dayDetail, (cache = new Map()));
  let detail = cache.get(date);
  if (detail === undefined) {
    const value = dayDetail(date);
    detail = !value ? null : typeof value === "string" ? { text: value, tone: "muted" } : value;
    cache.set(date, detail);
  }
  return detail;
}

interface Span {
  from: string;
  to: string;
}

/** 要画范围带的区间;拾取中跟随 `preview`,跨过不可用日时不画。 */
function bandSpan(input: CalendarModelInput): Span | null {
  if (input.mode !== "range") return null;
  const range = toRange(input.value);
  if (!range) return null;
  if (!input.view.picking) return range.to && range.to !== range.from ? { from: range.from, to: range.to } : null;
  const end = input.view.preview;
  if (!end || end === range.from) return null;
  const span = end < range.from ? { from: end, to: range.from } : { from: range.from, to: end };
  return rangeHasUnavailable(span.from, span.to, input) ? null : span;
}

/** 一格的范围带:起侧、止侧贴边还是到中线,以及换行处的 2px 圆角(按逻辑方向)。 */
function bandAttrs(date: string, column: number, span: Span, visible: (date: string) => boolean): Attrs | null {
  if (date < span.from || date > span.to) return null;
  const startEdge = date > span.from;
  const endEdge = date < span.to;
  const cutStart = startEdge && (column === 0 || !visible(addDays(date, -1)));
  const cutEnd = endEdge && (column === 6 || !visible(addDays(date, 1)));
  const touchesStart = (other: string) => visible(other) && other > span.from && other <= span.to;
  const touchesEnd = (other: string) => visible(other) && other >= span.from && other < span.to;
  const above = addDays(date, -7);
  const below = addDays(date, 7);
  return {
    "data-part": "band",
    "aria-hidden": "true",
    "data-start": startEdge ? "edge" : "center",
    "data-end": endEdge ? "edge" : "center",
    "data-round-top-start": flag(cutStart && !touchesStart(above)),
    "data-round-bottom-start": flag(cutStart && !touchesStart(below)),
    "data-round-top-end": flag(cutEnd && !touchesEnd(above)),
    "data-round-bottom-end": flag(cutEnd && !touchesEnd(below)),
  };
}

export function calendarModel(input: CalendarModelInput): CalendarModel {
  const {
    id,
    mode = "single",
    value,
    month,
    view,
    today,
    numberOfMonths = 1,
    locale = "en-US",
    showWeekNumber = false,
    startMonth,
    endMonth,
    cellSize,
  } = input;
  const weekStartsOn = input.weekStartsOn ?? (showWeekNumber ? 1 : localeWeekStart(locale));
  const showOutside = numberOfMonths === 1 && (input.showOutsideDays ?? true);
  const range = mode === "range" ? toRange(value) : null;
  const span = bandSpan(input);
  const ghost = view.ghost?.to ? (view.ghost as Span) : null;
  const firstMonth = calendarMonth(month, input);
  const monthList = Array.from({ length: numberOfMonths }, (_, index) => addMonths(firstMonth, index));
  const grids = monthList.map((each) => monthWeeks(each, weekStartsOn));

  const inView = (date: string) => monthList.some((each) => sameMonth(date, each));
  const isSelectedDate = (date: string) => (mode === "range" ? false : value === date);
  const focusable = (date: string) => inView(date) && !isUnavailable(date, input);
  // 漫游 tabindex:焦点日 > 选中日 > 今天 > 第一个可用日。
  const selectedDate = mode === "range" ? (range?.from ?? null) : (value as string | null);
  let tabDate = [view.focus, selectedDate, today].find((date): date is string => !!date && focusable(date));
  if (!tabDate) {
    tabDate = grids.flat(2).find(focusable);
  }

  const months = monthList.map((each, monthIndex): CalendarMonthModel => {
    const visible = (date: string) => showOutside ? true : sameMonth(date, each);
    const grid = grids[monthIndex] as string[][];
    const inGrid = (date: string) =>
      visible(date) && date >= (grid[0]?.[0] as string) && date <= (grid[grid.length - 1]?.[6] as string);
    return {
      month: each,
      title: monthTitle(each, locale),
      weeks: grid.map((week) => ({
        key: week[0] as string,
        number: localeWeekNumber(week[0] as string, weekStartsOn, locale),
        days: week.map((date, column): CalendarDayModel => {
          const outside = !sameMonth(date, each);
          const detailId = `${id}-${date}`;
          if (outside && !showOutside) {
            return {
              date,
              day: 0,
              cell: { role: "gridcell", "data-part": "cell", "data-hidden": "" },
              band: null,
              ghost: null,
              button: null,
              detail: null,
              detailId,
            };
          }
          const booked = matchesDate(date, input.booked);
          const unavailable = isUnavailable(date, input);
          const isStart = range?.from === date;
          const isEnd = !view.picking && range?.to === date;
          const selected = isStart || isEnd || isSelectedDate(date);
          const inRange = !!span && date > span.from && date < span.to;
          const candidate = view.picking && !!span && view.preview === date;
          const detail = outside ? null : detailOf(date, input.dayDetail);
          let name = fullDateName(date, locale);
          if (date === today) name = `Today, ${name}`;
          if (selected || (inRange && !view.picking)) name += ", selected";
          if (booked) name += ", booked";
          const ghostEnd = !!ghost && (date === ghost.from || date === ghost.to);
          return {
            date,
            day: Number(date.slice(8)),
            cell: {
              role: "gridcell",
              "data-part": "cell",
              "aria-selected": String(selected || (inRange && !view.picking)),
            },
            band: span ? bandAttrs(date, column, span, inGrid) : null,
            ghost:
              ghost && date >= ghost.from && date <= ghost.to
                ? {
                    ...(bandAttrs(date, column, ghost, inGrid) as Attrs),
                    // 单日范围没有色带,整格的实心块淡出。
                    ...(ghost.from === ghost.to ? { "data-start": "edge", "data-end": "edge" } : null),
                    "data-part": "ghost",
                    "data-solid": flag(ghostEnd),
                  }
                : null,
            button: {
              type: "button",
              tabindex: date === tabDate && !outside ? 0 : -1,
              "data-part": "day",
              "data-date": date,
              // 只有本月可用的日子参与悬停高亮。
              "data-zx-item": flag(!outside && !unavailable),
              "data-selected": flag(selected),
              "data-candidate": flag(candidate),
              "data-picking-from": flag(view.picking && isStart),
              "data-outside": flag(outside),
              "data-disabled": flag(unavailable),
              "data-booked": flag(booked),
              "data-today": flag(date === today),
              "data-has-detail": flag(!!detail),
              "aria-disabled": unavailable ? "true" : undefined,
              "aria-label": name,
              "aria-describedby": detail ? detailId : undefined,
            },
            detail,
            detailId,
          };
        }),
      })),
    };
  });

  return {
    root: {
      class: "zx-calendar",
      "data-zx-size": input.size,
      "data-months": String(numberOfMonths),
      "data-fill": flag(input.fill),
      "data-week-numbers": flag(showWeekNumber),
      "data-picking": flag(view.picking),
      style: {
        ...(cellSize ? { "--zx-calendar-cell": `${cellSize}px` } : null),
        // 并排的两个月按周数多的那个定高。
        "--zx-calendar-rows": String(Math.max(...grids.map((grid) => grid.length))),
      } as Record<string, string>,
    },
    months,
    weekdays: weekdayNames(weekStartsOn, locale),
    previousDisabled: !!startMonth && firstMonth <= startOfMonth(startMonth),
    nextDisabled: !!endMonth && addMonths(firstMonth, numberOfMonths - 1) >= startOfMonth(endMonth),
    range: mode === "range",
  };
}

export function monthGridAttrs(model: CalendarModel, month: CalendarMonthModel): Attrs {
  return {
    role: "grid",
    "data-part": "weeks",
    "data-month": month.month,
    "aria-label": month.title,
    "aria-multiselectable": model.range ? "true" : undefined,
  };
}

export function calendarNavAttrs(direction: "previous" | "next", disabled: boolean): Attrs {
  return {
    "data-part": "nav-button",
    "data-direction": direction,
    "data-disabled": flag(disabled),
    "aria-disabled": disabled ? "true" : undefined,
    "aria-label": `Go to the ${direction === "previous" ? "Previous" : "Next"} Month`,
  };
}

export function calendarNavTooltip(direction: "previous" | "next"): string {
  return direction === "previous" ? "Previous month" : "Next month";
}

export interface CalendarBehaviorOptions extends CalendarOptions {
  value: CalendarValue;
  month: string;
  view: CalendarView;
  onValueChange: (value: CalendarValue) => void;
  onMonthChange: (month: string) => void;
  onViewChange: (view: CalendarView) => void;
}

/** 实心格提交后多久内不过渡颜色(ms),避免接过高亮实心时闪一下空格。 */
const COMMIT_HOLD = 220;
const NAVIGATION: Record<string, true> = {
  ArrowLeft: true,
  ArrowRight: true,
  ArrowUp: true,
  ArrowDown: true,
  Home: true,
  End: true,
  PageUp: true,
  PageDown: true,
  Tab: true,
};
const GAP = 24;

export function calendarBehavior(root: HTMLElement, initial: CalendarBehaviorOptions): Behavior<CalendarBehaviorOptions> {
  trackModality();
  let options = initial;
  let view = initial.view;
  let previous: CalendarValue = initial.value;
  /** Escape 恢复原值时不留淡出残影。 */
  let restoring = false;
  let pendingFocus: string | null = null;
  let keyboard = false;
  let cancelLayout: (() => void) | null = null;
  const heights: number[] = [];
  /** 竖排时两个月份槽的间距;换月后再量就是新内容的了。 */
  let pitch = 0;
  let ghostTimer = 0;
  const events = new AbortController();
  const listen = { signal: events.signal };
  const months = root.querySelector<HTMLElement>(':scope > [data-part="months"]') as HTMLElement;

  /** 竖向排列时星期行粘在滚动容器顶部,翻月遮罩的上沿跟着它的底边。 */
  function measureHead(): void {
    const weekdays = months.querySelector<HTMLElement>(':scope > [data-part="sticky-weekdays"]');
    if (!weekdays || root.dataset.layout !== "vertical") return;
    months.style.setProperty(
      "--zx-calendar-head",
      `${weekdays.getBoundingClientRect().bottom - months.getBoundingClientRect().top}px`,
    );
  }
  // 翻月途中页面滚动时重量,每帧最多一次。
  let headFrame = 0;
  const followScroll = () => {
    if (!headFrame && root.hasAttribute("data-sliding")) {
      headFrame = requestAnimationFrame(() => {
        headFrame = 0;
        measureHead();
      });
    }
  };
  document.addEventListener("scroll", followScroll, { capture: true, passive: true });
  const nav = root.querySelector<HTMLElement>(':scope > [data-part="nav"]');
  const overlay = (name: string) => months.querySelector<HTMLElement>(`:scope > [data-part="${name}"]`) as HTMLElement;
  const fill = overlay("highlight");
  const inner = overlay("inner-ring");
  const ring = overlay("focus-ring");

  const rtl = () => getComputedStyle(root).direction === "rtl";
  const weekStart = () =>
    options.weekStartsOn ?? (options.showWeekNumber ? 1 : localeWeekStart(options.locale ?? "en-US"));
  const buttonOf = (date: string) =>
    months.querySelector<HTMLElement>(`[data-part="weeks"]:not([data-ghost]) [data-date="${date}"]:not([data-outside])`);

  function setView(patch: Partial<CalendarView>): void {
    const next = { ...view, ...patch };
    if (
      next.picking === view.picking &&
      next.preview === view.preview &&
      next.focus === view.focus &&
      sameValue(next.ghost, view.ghost)
    ) {
      return;
    }
    view = next;
    options.onViewChange(next);
  }

  /** 实心格上的内描边与焦点环跟着同一个矩形走。 */
  function follow(element: HTMLElement, rect: Rect | null, visible: boolean, outset: number): void {
    if (!rect || !visible) {
      animate(element, { opacity: 0 }, { exit: "fast" });
      return;
    }
    const to = { x: rect.x - outset, y: rect.y - outset, width: rect.width + outset * 2, height: rect.height + outset * 2 };
    const hidden = (current(element, "opacity") ?? 0) === 0;
    animate(element, to, hidden ? "instant" : "fast");
    animate(element, { opacity: 1 }, "fast");
  }

  let entered = false;
  const pickingStart = () => months.querySelector<HTMLElement>("[data-picking-from]");

  /** 拾取中的候选终点;范围会跨过不可用日时不算。 */
  function isCandidate(item: HTMLElement): boolean {
    const from = pickingStart()?.dataset.date;
    const to = item.dataset.date;
    if (!view.picking || !from || !to || item.hasAttribute("data-picking-from")) return false;
    return !rangeHasUnavailable(from < to ? from : to, from < to ? to : from, options);
  }

  function paintActive(item: HTMLElement | null): void {
    const candidate = !!item && isCandidate(item);
    fill.toggleAttribute("data-solid", candidate);
    const shown = !!item && (candidate || item.hasAttribute("data-selected"));
    // 内描边始终跟高亮走同一个矩形和弹簧,只有不透明度单独开关。
    if (item) {
      const rect = offsetRect(item, months);
      if (rect) {
        if (!entered) {
          const start = view.picking ? pickingStart() : null;
          animate(inner, { ...((start && offsetRect(start, months)) || rect) }, "instant");
        }
        animate(inner, { ...rect }, "fast");
      }
    }
    animate(inner, { opacity: shown ? 1 : 0 }, shown ? "fast" : { exit: "fast" });
    entered = !!item;
  }

  const hover = highlight.behavior(months, highlightOptions());

  function highlightOptions(): highlight.HighlightOptions {
    return {
      highlight: fill,
      axis: "xy",
      gapClick: false,
      isSelected: () => false,
      // 拾取中重新进入:实心块在起点原位出现,再滑到指针下。
      from: () => {
        const start = view.picking ? pickingStart() : null;
        return start && offsetRect(start, months);
      },
      fadeIn: !view.picking,
      onActiveChange: (item) => {
        paintActive(item);
        setView({ preview: view.picking ? (item?.dataset.date ?? null) : null });
        if (item && keyboard) follow(ring, offsetRect(item, months), true, 2);
      },
    };
  }

  const navHover = nav
    ? highlight.behavior(nav, {
        items: "[data-part='nav-button']",
        highlight: nav.querySelector<HTMLElement>(':scope > [data-part="nav-highlight"]'),
        axis: "x",
        gapClick: false,
      })
    : null;
  const pressing = press.behavior(months, { selector: "[data-part='day']" });

  function hideRing(): void {
    keyboard = false;
    animate(ring, { opacity: 0 }, { exit: "fast" });
  }

  function pick(date: string, button: HTMLElement): void {
    const { mode = "single", value, required } = options;
    if (mode === "single") {
      options.onValueChange(pickSingle(value, date, required));
      return;
    }
    const result = pickRange(toRange(value), view.picking, date, options);
    if (result.picking && !view.picking) previous = value;
    if (!result.picking && view.picking && result.value) {
      button.setAttribute("data-commit", "");
      window.setTimeout(() => button.removeAttribute("data-commit"), COMMIT_HOLD);
    }
    setView({ picking: result.picking, preview: null });
    options.onValueChange(result.value);
  }

  function page(direction: 1 | -1): void {
    const next = calendarMonth(addMonths(options.month, direction), options);
    if (next !== startOfMonth(options.month)) options.onMonthChange(next);
  }

  root.addEventListener(
    "click",
    (event) => {
      const target = event.target as Element;
      const button = target.closest<HTMLElement>("[data-part='day']");
      if (button && months.contains(button)) {
        if (!button.hasAttribute("data-disabled") && button.dataset.date) pick(button.dataset.date, button);
        return;
      }
      const arrow = target.closest<HTMLElement>("[data-part='nav-button']");
      if (arrow && !arrow.hasAttribute("data-disabled")) page(arrow.dataset.direction === "previous" ? -1 : 1);
    },
    listen,
  );
  root.addEventListener(
    "keydown",
    (event) => {
      if (event.key === "Escape" && view.picking) {
        event.preventDefault();
        event.stopPropagation();
        restoring = true;
        setView({ picking: false, preview: null });
        // 给外层选择器同步读:这次报值只是放弃拾取。
        root.setAttribute("data-restoring", "");
        options.onValueChange(previous);
        root.removeAttribute("data-restoring");
        return;
      }
      if (NAVIGATION[event.key]) keyboard = true;
      const date = (event.target as HTMLElement).dataset.date;
      if (!date || event.altKey || event.metaKey || event.ctrlKey) return;
      const target = moveDate(date, event.key, {
        weekStartsOn: weekStart(),
        shift: event.shiftKey,
        rtl: rtl(),
        startMonth: options.startMonth,
        endMonth: options.endMonth,
        disabled: options.disabled,
        booked: options.booked,
        available: options.available,
      });
      if (target === null) return;
      event.preventDefault();
      if (target === date) return;
      const button = buttonOf(target);
      setView({ focus: target });
      if (button) {
        button.focus({ preventScroll: false });
      } else {
        pendingFocus = target;
        options.onMonthChange(calendarMonth(target, options));
      }
    },
    listen,
  );
  root.addEventListener(
    "focusin",
    (event) => {
      const button = (event.target as Element).closest<HTMLElement>("[data-part='day']");
      if (!button) return;
      // 点过的日子也成为 Tab 停靠点。
      if (!button.hasAttribute("data-disabled") && !button.hasAttribute("data-outside")) {
        setView({ focus: button.dataset.date ?? null });
      }
      if (lastInput() === "keyboard") keyboard = true;
      if (keyboard) follow(ring, offsetRect(button, months), true, 2);
    },
    listen,
  );
  // 不可用的日子鼠标点不出焦点。
  root.addEventListener(
    "mousedown",
    (event) => {
      if ((event.target as Element).closest("[data-part='day'][data-disabled]")) event.preventDefault();
    },
    listen,
  );
  root.addEventListener(
    "focusout",
    (event) => {
      if (!pendingFocus && !months.contains(event.relatedTarget as Node | null)) hideRing();
    },
    listen,
  );
  root.addEventListener("pointermove", (event) => event.pointerType !== "touch" && keyboard && hideRing(), listen);
  root.addEventListener("pointerdown", hideRing, listen);
  root.addEventListener(
    "animationend",
    (event) => {
      if ((event.target as Element).getAttribute("data-part") === "ghost") setView({ ghost: null });
    },
    listen,
  );

  /* ── 布局:排列方向、翻页列宽、换月动画 ── */

  function layout(): void {
    const two = (options.numberOfMonths ?? 1) === 2;
    let direction: string = "single";
    if (two) {
      direction = options.orientation ?? "auto";
      if (direction === "auto") {
        const style = getComputedStyle(root);
        const cell =
          parseFloat(style.getPropertyValue("--zx-calendar-cell")) ||
          parseFloat(style.getPropertyValue("--zx-calendar-cell-default")) ||
          36;
        const needed = (7 + (options.showWeekNumber ? 0.75 : 0)) * cell * 2 + GAP + 16;
        const parent = root.parentElement;
        let room = needed;
        if (parent) {
          const box = getComputedStyle(parent);
          room = parent.clientWidth - parseFloat(box.paddingLeft) - parseFloat(box.paddingRight);
        }
        direction = room >= needed ? "horizontal" : "vertical";
      }
    }
    root.setAttribute("data-layout", direction);
    if (options.fill) {
      const column = months.querySelector<HTMLElement>("[data-part='weeks']:not([data-ghost]) [data-part='cell']");
      if (column) root.style.setProperty("--zx-calendar-column", `${column.getBoundingClientRect().width}px`);
    }
    months.querySelectorAll<HTMLElement>("[data-part='clip']").forEach((clip, index) => {
      heights[index] = clip.offsetHeight;
    });
    const panels = months.querySelectorAll<HTMLElement>(":scope > [data-part='month']");
    pitch = panels.length > 1 ? (panels[1] as HTMLElement).offsetTop - (panels[0] as HTMLElement).offsetTop : 0;
    hover.remeasure();
  }

  const resize = new ResizeObserver(() => {
    cancelLayout ??= frame(() => {
      cancelLayout = null;
      layout();
    });
  });
  resize.observe(root.parentElement ?? root);
  resize.observe(months);

  /** 框架按月份换掉标题与周网格节点:旧节点克隆一份留在原地滑出。 */
  const swaps = new MutationObserver((records) => {
    const removed: HTMLElement[] = [];
    const added: HTMLElement[] = [];
    const homes = new Map<HTMLElement, Node>();
    for (const record of records) {
      for (const node of record.removedNodes) {
        if (node instanceof HTMLElement && node.dataset.month && !node.hasAttribute("data-ghost")) {
          removed.push(node);
          homes.set(node, record.target);
        }
      }
      for (const node of record.addedNodes) {
        if (node instanceof HTMLElement && node.dataset.month && !node.hasAttribute("data-ghost")) added.push(node);
      }
    }
    const before = removed[0]?.dataset.month;
    const after = added[0]?.dataset.month;
    if (!before || !after) return;
    slide(removed, added, homes, monthsBetween(before, after) > 0 ? 1 : -1);
  });
  swaps.observe(months, { childList: true, subtree: true });

  function slide(removed: HTMLElement[], added: HTMLElement[], homes: Map<HTMLElement, Node>, sign: number): void {
    const two = (options.numberOfMonths ?? 1) === 2;
    const vertical = root.getAttribute("data-layout") === "vertical";
    const forward = vertical || !rtl() ? sign : -sign;
    const panels = [...months.querySelectorAll<HTMLElement>(":scope > [data-part='month']")];
    const width = panels[0]?.offsetWidth ?? 0;
    const distance = vertical ? pitch || width : two ? width + GAP : (width + GAP) / 3;
    const axis = vertical ? "y" : "x";
    const reduced = reducedMotion();
    const fade = !two || reduced;
    const shown = new Set(added.map((node) => node.dataset.month));
    measureHead();
    root.setAttribute("data-sliding", "");
    let running = 0;
    const done = () => {
      if (--running === 0) root.removeAttribute("data-sliding");
    };
    // 连续翻页时从当前位置接着走。
    const carried = removed[0] ? (current(removed[0], axis) ?? 0) : 0;
    for (const old of removed) {
      const home = homes.get(old) as HTMLElement;
      for (const stale of home.querySelectorAll(":scope > [data-ghost]")) stale.remove();
      // 仍在屏幕上的月份只保留进场的那一份。
      if (two && !reduced && shown.has(old.dataset.month)) continue;
      const offset = current(old, axis) ?? 0;
      const ghost = old.cloneNode(true) as HTMLElement;
      ghost.setAttribute("data-ghost", "");
      ghost.setAttribute("aria-hidden", "true");
      ghost.inert = true;
      ghost.removeAttribute("role");
      for (const node of ghost.querySelectorAll("[id], [data-zx-item], [data-date]")) {
        node.removeAttribute("id");
        node.removeAttribute("data-zx-item");
        node.removeAttribute("data-date");
      }
      home.append(ghost);
      running++;
      // 位移时退场也用弹簧,新旧两块才对得上;减少动态效果时只剩缓出淡出。
      animate(ghost, { [axis]: -forward * distance, opacity: fade ? 0 : 1 }, reduced ? { exit: "moderate" } : "moderate", {
        from: { [axis]: offset, opacity: current(old, "opacity") ?? 1 },
        onComplete: () => {
          ghost.remove();
          done();
        },
      });
    }
    for (const node of added) {
      animate(node, { [axis]: 0 }, "moderate", { from: { [axis]: carried + forward * distance } });
      if (fade) animate(node, { opacity: 1 }, "moderate", { from: { opacity: 0 } });
    }
    months.querySelectorAll<HTMLElement>("[data-part='clip']").forEach((clip, index) => {
      const weeks = clip.querySelector<HTMLElement>(":scope > [data-part='weeks']:not([data-ghost])");
      const from = heights[index];
      const to = weeks?.offsetHeight;
      if (!from || !to || from === to) return;
      heights[index] = to;
      animate(clip, { height: to }, "moderate", {
        from: { height: from },
        onComplete: () => {
          forget(clip, "height");
          clip.style.height = "";
        },
      });
    });
  }

  animate(fill, { opacity: 0 }, "instant");
  animate(inner, { opacity: 0 }, "instant");
  animate(ring, { opacity: 0 }, "instant");
  layout();
  // 默认值只有起点时直接处于拾取中。
  const open = initial.mode === "range" ? toRange(initial.value) : null;
  if (open && open.to === undefined) setView({ picking: true });
  if (initial.autoFocus) {
    frame(() => {
      const target = months.querySelector<HTMLElement>("[data-part='day'][tabindex='0']");
      target?.focus({ preventScroll: true, focusVisible: lastInput() === "keyboard" } as FocusOptions);
    });
  }

  return {
    update(next) {
      const before = options;
      options = next;
      view = next.view;
      if (!sameValue(before.value, next.value)) {
        const old = typeof before.value === "object" ? before.value : null;
        if (!restoring && old?.to) {
          setView({ ghost: old });
          // 旧范围不在显示的月份里时没有节点,等不到 animationend。
          window.clearTimeout(ghostTimer);
          ghostTimer = window.setTimeout(() => setView({ ghost: null }), spring.moderate.exit * 1000);
        }
        restoring = false;
        // 只有起点就是拾取中;完整范围或清空退出拾取。
        const range = next.mode === "range" ? toRange(next.value) : null;
        const picking = !!range && range.to === undefined;
        if (view.picking !== picking) setView({ picking, preview: null });
      }
      hover.update(highlightOptions());
      const moved = before.month !== next.month;
      if (moved) {
        animate(fill, { opacity: 0 }, "instant");
        animate(inner, { opacity: 0 }, "instant");
        animate(ring, { opacity: 0 }, "instant");
      }
      if (pendingFocus) {
        const button = buttonOf(pendingFocus);
        if (button) {
          pendingFocus = null;
          button.focus({ preventScroll: true });
        }
      }
      if (
        moved ||
        before.numberOfMonths !== next.numberOfMonths ||
        before.orientation !== next.orientation ||
        before.fill !== next.fill ||
        before.cellSize !== next.cellSize ||
        before.showWeekNumber !== next.showWeekNumber
      ) {
        cancelLayout ??= frame(() => {
          cancelLayout = null;
          layout();
        });
      } else {
        paintActive(hover.active);
      }
    },
    destroy() {
      events.abort();
      resize.disconnect();
      swaps.disconnect();
      document.removeEventListener("scroll", followScroll, { capture: true });
      cancelAnimationFrame(headFrame);
      window.clearTimeout(ghostTimer);
      cancelLayout?.();
      hover.destroy();
      navHover?.destroy();
      pressing.destroy();
    },
  };
}
