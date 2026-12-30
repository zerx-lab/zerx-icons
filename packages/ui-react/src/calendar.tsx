import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/calendar.css";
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
  type CalendarOptions,
  type CalendarValue,
} from "@zerx-ui/core/calendar";
import { todayDate, utcTodayDate } from "@zerx-ui/core/date";
import { chevronRight } from "@zerx-ui/core/glyphs";
import { useId, useState, useSyncExternalStore, type ComponentPropsWithRef, type ReactNode } from "react";
import { reactProps, useBehavior, useControllable, useMergedRefs } from "./adapter.ts";
import { Button } from "./button.tsx";
import { Icon } from "./icon.tsx";
import { Tooltip, TooltipGroup } from "./tooltip.tsx";

export type { CalendarMode, CalendarOrientation, CalendarValue, DateMatcher, DateRange, DayDetail } from "@zerx-ui/core/calendar";

export interface CalendarProps
  extends Omit<ComponentPropsWithRef<"div">, "defaultValue" | "onChange">,
    CalendarOptions {
  value?: CalendarValue;
  defaultValue?: CalendarValue;
  onValueChange?: (value: CalendarValue) => void;
  month?: string;
  defaultMonth?: string;
  onMonthChange?: (month: string) => void;
}

const subscribeNever = () => () => {};

export function Calendar({
  mode,
  value: valueProp,
  defaultValue = null,
  onValueChange,
  required,
  min,
  max,
  booked,
  available,
  disabled,
  dayDetail,
  numberOfMonths,
  orientation,
  cellSize,
  fill,
  showWeekNumber,
  showOutsideDays,
  weekStartsOn,
  locale,
  today: todayProp,
  month: monthProp,
  defaultMonth,
  onMonthChange,
  startMonth,
  endMonth,
  autoFocus,
  hideNavigation,
  size,
  className,
  style,
  ref,
  ...props
}: CalendarProps): ReactNode {
  // 服务端与水合的那一次按 UTC 日期,之后换成本地日期。
  const local = useSyncExternalStore(subscribeNever, todayDate, utcTodayDate);
  const today = todayProp ?? local;
  const [value, setValue] = useControllable(valueProp, defaultValue, onValueChange);
  const options: CalendarOptions = {
    mode,
    required,
    min,
    max,
    booked,
    available,
    disabled,
    dayDetail,
    numberOfMonths,
    orientation,
    cellSize,
    fill,
    showWeekNumber,
    showOutsideDays,
    weekStartsOn,
    locale,
    startMonth,
    endMonth,
    autoFocus,
    hideNavigation,
    size,
  };
  // `null`:还没翻过页,跟着 `today` 走(水合前后是同一套 UTC 规则)。
  const [chosenMonth, setMonth] = useControllable<string | null>(monthProp, defaultMonth ?? null, (next) => {
    if (next !== null) onMonthChange?.(next);
  });
  const month = calendarMonth(chosenMonth ?? today, options);
  const [view, setView] = useState(initialCalendarView);
  const id = useId();
  const model = calendarModel({ ...options, id, value, month, view, today });
  const [behaviorRef] = useBehavior(calendarBehavior, {
    ...options,
    value,
    month,
    view,
    onValueChange: setValue,
    onMonthChange: setMonth,
    onViewChange: setView,
  });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const { style: modelStyle, ...rootAttrs } = model.root;
  const attrs = reactProps(rootAttrs);

  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} style={{ ...modelStyle, ...style }} ref={rootRef}>
      {!hideNavigation && (
        <div data-part="nav">
          <div data-part="nav-highlight" aria-hidden="true" />
          <TooltipGroup delayDuration={200}>
            {(["previous", "next"] as const).map((direction) => (
              <Tooltip key={direction} content={calendarNavTooltip(direction)}>
                <Button
                  variant="ghost"
                  size="icon"
                  {...reactProps(
                    calendarNavAttrs(direction, direction === "previous" ? model.previousDisabled : model.nextDisabled),
                  )}
                >
                  <Icon glyph={chevronRight} />
                </Button>
              </Tooltip>
            ))}
          </TooltipGroup>
        </div>
      )}
      <div data-part="months">
        <div data-part="highlight" aria-hidden="true" />
        <div data-part="inner-ring" aria-hidden="true" />
        <div data-part="focus-ring" aria-hidden="true" />
        <div data-part="sticky-weekdays" aria-hidden="true">
          {showWeekNumber && <span data-part="week-number" />}
          {model.weekdays.map((day) => (
            <span key={day.long} data-part="weekday">
              {day.short}
            </span>
          ))}
        </div>
        {model.months.map((each, index) => (
          // 月份槽按位置保留,里面的标题和周网格按月份换节点,换月动画靠它。
          <div key={index} data-part="month">
            <div data-part="caption">
              <div key={each.month} data-part="title" data-month={each.month} role="status" aria-live="polite">
                {each.title}
              </div>
            </div>
            <div data-part="clip">
              <div key={each.month} {...reactProps(monthGridAttrs(model, each))}>
                <div role="row" data-part="weekdays">
                  {showWeekNumber && <span role="columnheader" data-part="week-number" aria-label="Week Number" />}
                  {model.weekdays.map((day) => (
                    <span key={day.long} role="columnheader" data-part="weekday" aria-label={day.long}>
                      {day.short}
                    </span>
                  ))}
                </div>
                <div role="rowgroup" data-part="body">
                  {each.weeks.map((week) => (
                    <div key={week.key} role="row" data-part="week">
                      {showWeekNumber && (
                        <span role="rowheader" data-part="week-number">
                          {week.number}
                        </span>
                      )}
                      {week.days.map((day) => (
                        <Day key={day.date} day={day} />
                      ))}
                    </div>
                  ))}
                </div>
              </div>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

function Day({ day }: { day: CalendarDayModel }): ReactNode {
  return (
    <div {...reactProps(day.cell)}>
      {day.ghost && <span {...reactProps(day.ghost)} />}
      {day.band && <span {...reactProps(day.band)} />}
      {day.button && (
        <button {...reactProps(day.button)}>
          <span data-part="number">{day.day}</span>
          {day.detail && (
            <span data-part="detail" id={day.detailId} data-tone={day.detail.tone}>
              {day.detail.text}
            </span>
          )}
        </button>
      )}
    </div>
  );
}
