import type { CalendarValue } from "@zerx-ui/core/calendar";
import type { DatePreset, HourCycle, TimeRange } from "@zerx-ui/core/date-picker";
import type { HTMLAttributes } from "svelte/elements";
import type { CalendarProps } from "./calendar";

export { default as DatePicker } from "./DatePicker.svelte";
export type { DatePreset, HourCycle, TimeRange };

export type DatePickerProps = Omit<HTMLAttributes<HTMLDivElement>, "defaultValue" | "onchange" | "id" | "children"> &
  Pick<
    CalendarProps,
    | "mode"
    | "numberOfMonths"
    | "orientation"
    | "booked"
    | "available"
    | "min"
    | "max"
    | "dayDetail"
    | "cellSize"
    | "showWeekNumber"
    | "weekStartsOn"
    | "locale"
    | "size"
  > & {
    value?: CalendarValue;
    defaultValue?: CalendarValue;
    onValueChange?: (value: CalendarValue) => void;
    presets?: DatePreset[];
    variant?: "outline" | "ghost";
    placeholder?: string;
    disabled?: boolean;
    clearable?: boolean;
    fitLabel?: boolean;
    typeable?: boolean;
    open?: boolean;
    defaultOpen?: boolean;
    onOpenChange?: (open: boolean) => void;
    time?: string | null;
    defaultTime?: string | null;
    onTimeChange?: (time: string | null) => void;
    timeRange?: TimeRange | null;
    defaultTimeRange?: TimeRange | null;
    onTimeRangeChange?: (range: TimeRange | null) => void;
    step?: number;
    hourCycle?: HourCycle;
    disabledDays?: CalendarProps["disabled"];
    name?: string;
    id?: string;
    ariaLabel?: string;
    ref?: HTMLDivElement | null;
  };
