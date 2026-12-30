import type { CalendarMode, CalendarOptions, CalendarOrientation, CalendarValue } from "@zerx-ui/core/calendar";
import type { ExtractPublicPropTypes, PropType } from "vue";

const matchers = [String, Object, Array, Function] as PropType<CalendarOptions["disabled"]>;
// 布尔一律默认 `undefined`:core 区分“没传”和 `false`。
const flag = { type: Boolean, default: undefined };

export const calendarProps = {
  mode: String as PropType<CalendarMode>,
  /** 受控值,可用 `v-model:value`;`null` 表示空。 */
  value: [String, Object] as PropType<CalendarValue>,
  defaultValue: { type: [String, Object] as PropType<CalendarValue>, default: null },
  required: flag,
  min: Number,
  max: Number,
  booked: matchers,
  available: matchers,
  disabled: matchers,
  dayDetail: Function as PropType<NonNullable<CalendarOptions["dayDetail"]>>,
  numberOfMonths: Number as PropType<1 | 2>,
  orientation: String as PropType<CalendarOrientation>,
  cellSize: Number,
  fill: flag,
  showWeekNumber: flag,
  showOutsideDays: flag,
  weekStartsOn: Number as PropType<NonNullable<CalendarOptions["weekStartsOn"]>>,
  locale: String,
  today: String,
  /** 受控的首个显示月(该月任意一天),可用 `v-model:month`。 */
  month: String,
  defaultMonth: String,
  startMonth: String,
  endMonth: String,
  autoFocus: flag,
  hideNavigation: flag,
  size: String as PropType<"default" | "compact">,
};

export type CalendarProps = ExtractPublicPropTypes<typeof calendarProps>;
