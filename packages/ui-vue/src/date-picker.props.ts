import type { DatePreset, HourCycle, TimeRange } from "@zerx-ui/core/date-picker";
import type { ExtractPublicPropTypes, PropType } from "vue";
import { calendarProps } from "./calendar.props.ts";

export const datePickerProps = {
  mode: { ...calendarProps.mode, default: "single" as const },
  /** 受控值,可用 `v-model:value`;`null` 表示空。 */
  value: calendarProps.value,
  defaultValue: calendarProps.defaultValue,
  presets: Array as PropType<DatePreset[]>,
  variant: { type: String as PropType<"outline" | "ghost">, default: "outline" },
  size: calendarProps.size,
  placeholder: String,
  disabled: Boolean,
  clearable: { type: Boolean, default: true },
  fitLabel: Boolean,
  typeable: Boolean,
  /** 可用 `v-model:open`。 */
  open: { type: Boolean, default: undefined },
  defaultOpen: Boolean,
  /** 传了它(或 `defaultTime`)才有时间段;可用 `v-model:time`。 */
  time: String as PropType<string | null>,
  defaultTime: String as PropType<string | null>,
  /** 传了它(或 `defaultTimeRange`)才有起止时间段;可用 `v-model:timeRange`。 */
  timeRange: Object as PropType<TimeRange | null>,
  defaultTimeRange: Object as PropType<TimeRange | null>,
  step: { type: Number, default: 15 },
  hourCycle: Number as PropType<HourCycle>,
  locale: String,
  numberOfMonths: calendarProps.numberOfMonths,
  orientation: { ...calendarProps.orientation, default: "auto" as const },
  booked: calendarProps.booked,
  available: calendarProps.available,
  min: Number,
  max: Number,
  disabledDays: calendarProps.disabled,
  dayDetail: calendarProps.dayDetail,
  cellSize: Number,
  showWeekNumber: Boolean,
  weekStartsOn: calendarProps.weekStartsOn,
  /** 表单字段名。 */
  name: String,
  id: String,
  ariaLabel: String,
};

export type DatePickerProps = ExtractPublicPropTypes<typeof datePickerProps>;
