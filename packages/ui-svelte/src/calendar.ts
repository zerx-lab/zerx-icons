import type { CalendarOptions, CalendarValue } from "@zerx-ui/core/calendar";
import type { HTMLAttributes } from "svelte/elements";

export { default as Calendar } from "./Calendar.svelte";
export type { CalendarMode, CalendarOrientation, CalendarValue, DateMatcher, DateRange, DayDetail } from "@zerx-ui/core/calendar";

export type CalendarProps = Omit<HTMLAttributes<HTMLDivElement>, "defaultValue" | "onchange" | "children"> &
  CalendarOptions & {
    value?: CalendarValue;
    defaultValue?: CalendarValue;
    onValueChange?: (value: CalendarValue) => void;
    /** 当作今天的日期;不传取本地日期。 */
    today?: string;
    month?: string;
    defaultMonth?: string;
    onMonthChange?: (month: string) => void;
    ref?: HTMLDivElement | null;
  };
