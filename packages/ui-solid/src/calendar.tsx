import { cx } from "@zerx-ui/core/attrs";
import {
  calendarBehavior,
  calendarModel,
  calendarMonth,
  calendarNavAttrs,
  calendarNavTooltip,
  initialCalendarView,
  monthGridAttrs,
  type CalendarDayModel,
  type CalendarModel,
  type CalendarMonthModel,
  type CalendarOptions,
  type CalendarValue,
} from "@zerx-ui/core/calendar";
import { todayDate, utcTodayDate } from "@zerx-ui/core/date";
import { chevronRight } from "@zerx-ui/core/glyphs";
import {
  createMemo,
  createSignal,
  createUniqueId,
  For,
  Index,
  onMount,
  sharedConfig,
  Show,
  splitProps,
  type Accessor,
  type JSX,
} from "solid-js";
import { isServer } from "solid-js/web";
import { createBehavior, createControllable, domAttrs, mergeRefs } from "./adapter.ts";
import { Button } from "./button.tsx";
import { Icon } from "./icon.tsx";
import { Tooltip, TooltipGroup } from "./tooltip.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/calendar.css";

export type { CalendarMode, CalendarOrientation, CalendarValue, DateMatcher, DateRange, DayDetail } from "@zerx-ui/core/calendar";

export type CalendarProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "children" | "onChange" | "style"> &
  CalendarOptions & {
    value?: CalendarValue;
    defaultValue?: CalendarValue;
    onValueChange?: (value: CalendarValue) => void;
    month?: string;
    defaultMonth?: string;
    onMonthChange?: (month: string) => void;
    style?: JSX.CSSProperties;
  };

/** 今天的日期:服务端与水合的那一次按 UTC,之后换成本地日期。 */
export function createToday(): Accessor<string> {
  const [today, setToday] = createSignal(isServer || sharedConfig.context ? utcTodayDate() : todayDate());
  onMount(() => setToday(todayDate()));
  return today;
}

const optionKeys = [
  "mode",
  "required",
  "min",
  "max",
  "booked",
  "available",
  "disabled",
  "dayDetail",
  "numberOfMonths",
  "orientation",
  "cellSize",
  "fill",
  "showWeekNumber",
  "showOutsideDays",
  "weekStartsOn",
  "locale",
  "startMonth",
  "endMonth",
  "autoFocus",
  "hideNavigation",
  "size",
] as const satisfies readonly (keyof CalendarOptions)[];

export function Calendar(props: CalendarProps): JSX.Element {
  const [picked, local, rest] = splitProps(props, optionKeys, [
    "value",
    "defaultValue",
    "onValueChange",
    "today",
    "month",
    "defaultMonth",
    "onMonthChange",
    "class",
    "style",
    "ref",
  ]);
  const clientToday = createToday();
  const today = () => local.today ?? clientToday();
  const [value, setValue] = createControllable<CalendarValue>(
    () => local.value,
    local.defaultValue ?? null,
    (next) => local.onValueChange?.(next),
  );
  // `null`:还没翻过页,跟着 `today` 走。
  const [chosenMonth, setMonth] = createControllable<string | null>(
    () => local.month,
    local.defaultMonth ?? null,
    (next) => {
      if (next !== null) local.onMonthChange?.(next);
    },
  );
  const month = createMemo(() => calendarMonth(chosenMonth() ?? today(), picked));
  const [view, setView] = createSignal(initialCalendarView);
  const id = createUniqueId();
  const model = createMemo(() =>
    calendarModel({ ...picked, id, value: value(), month: month(), view: view(), today: today() }),
  );
  const behavior = createBehavior(calendarBehavior, () => ({
    ...picked,
    value: value(),
    month: month(),
    view: view(),
    onValueChange: setValue,
    onMonthChange: setMonth,
    onViewChange: setView,
  }));
  const root = createMemo(() => {
    const { style, ...attrs } = model().root;
    return { style, attrs: domAttrs(attrs) };
  });

  return (
    <div
      {...rest}
      {...root().attrs}
      class={cx(root().attrs.class, local.class)}
      style={{ ...root().style, ...local.style }}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <Show when={!picked.hideNavigation}>
        <div data-part="nav">
          <div data-part="nav-highlight" aria-hidden="true" />
          <TooltipGroup delayDuration={200}>
            <For each={["previous", "next"] as const}>
              {(direction) => (
                <Tooltip content={calendarNavTooltip(direction)}>
                  <Button
                    variant="ghost"
                    size="icon"
                    {...domAttrs(
                      calendarNavAttrs(
                        direction,
                        direction === "previous" ? model().previousDisabled : model().nextDisabled,
                      ),
                    )}
                  >
                    <Icon glyph={chevronRight} />
                  </Button>
                </Tooltip>
              )}
            </For>
          </TooltipGroup>
        </div>
      </Show>
      <div data-part="months">
        <div data-part="highlight" aria-hidden="true" />
        <div data-part="inner-ring" aria-hidden="true" />
        <div data-part="focus-ring" aria-hidden="true" />
        <div data-part="sticky-weekdays" aria-hidden="true">
          <Show when={picked.showWeekNumber}>
            <span data-part="week-number" />
          </Show>
          <Index each={model().weekdays}>
            {(day) => <span data-part="weekday">{day().short}</span>}
          </Index>
        </div>
        {/* 月份槽按位置保留,里面的标题和周网格按月份换节点,换月动画靠它。 */}
        <Index each={model().months}>
          {(each) => <Month model={model()} each={each()} showWeekNumber={picked.showWeekNumber} />}
        </Index>
      </div>
    </div>
  );
}

function Month(props: { model: CalendarModel; each: CalendarMonthModel; showWeekNumber: boolean | undefined }): JSX.Element {
  const id = createMemo(() => props.each.month);
  // 换月时旧节点销毁前不能换成新月份的内容。
  const held = (month: string) =>
    createMemo<CalendarMonthModel>((previous) => (props.each.month === month ? props.each : previous), props.each);
  return (
    <div data-part="month">
      <div data-part="caption">
        <Show keyed when={id()}>
          {(month) => {
            const data = held(month);
            return (
              <div data-part="title" data-month={month} role="status" aria-live="polite">
                {data().title}
              </div>
            );
          }}
        </Show>
      </div>
      <div data-part="clip">
        <Show keyed when={id()}>
          {(month) => {
            const data = held(month);
            const weeks = createMemo(() => new Map(data().weeks.map((week) => [week.key, week])));
            return (
              <div {...domAttrs(monthGridAttrs(props.model, data()))}>
                <div role="row" data-part="weekdays">
                  <Show when={props.showWeekNumber}>
                    <span role="columnheader" data-part="week-number" aria-label="Week Number" />
                  </Show>
                  <Index each={props.model.weekdays}>
                    {(day) => (
                      <span role="columnheader" data-part="weekday" aria-label={day().long}>
                        {day().short}
                      </span>
                    )}
                  </Index>
                </div>
                <div role="rowgroup" data-part="body">
                  <For each={data().weeks.map((week) => week.key)}>
                    {(key) => {
                      const week = createMemo<CalendarMonthModel["weeks"][number]>(
                        (previous) => weeks().get(key) ?? previous,
                        weeks().get(key) as CalendarMonthModel["weeks"][number],
                      );
                      return (
                        <div role="row" data-part="week">
                          <Show when={props.showWeekNumber}>
                            <span role="rowheader" data-part="week-number">
                              {week().number}
                            </span>
                          </Show>
                          <Index each={week().days}>{(day) => <Day day={day()} />}</Index>
                        </div>
                      );
                    }}
                  </For>
                </div>
              </div>
            );
          }}
        </Show>
      </div>
    </div>
  );
}

function Day(props: { day: CalendarDayModel }): JSX.Element {
  return (
    <div {...domAttrs(props.day.cell)}>
      <Show when={props.day.ghost}>{(ghost) => <span {...domAttrs(ghost())} />}</Show>
      <Show when={props.day.band}>{(band) => <span {...domAttrs(band())} />}</Show>
      <Show when={props.day.button}>
        {(button) => (
          <button {...domAttrs(button())}>
            <span data-part="number">{props.day.day}</span>
            <Show when={props.day.detail}>
              {(detail) => (
                <span data-part="detail" id={props.day.detailId} data-tone={detail().tone}>
                  {detail().text}
                </span>
              )}
            </Show>
          </button>
        )}
      </Show>
    </div>
  );
}
