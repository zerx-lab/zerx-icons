import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/date-picker.css";
import { cx } from "@zerx-ui/core/attrs";
import { startOfMonth, todayDate, toRange, utcTodayDate } from "@zerx-ui/core/date";
import {
  dateClearAttrs,
  dateInputAttrs,
  dateInputBehavior,
  dateLabelSlots,
  datePickerAttrs,
  datePickerBehavior,
  datePickerFormValue,
  calendarRestoring,
  datePickerOrientation,
  discardDateDraft,
  datePickerPick,
  dateSegmentAttrs,
  endSlots,
  formatDateLabel,
  formatDuration,
  formatTime,
  minutesOf,
  parseDateInput,
  parseRangeInput,
  presetAttrs,
  presetSelected,
  quietFocusTarget,
  presetsAttrs,
  presetsBehavior,
  setTimeRange,
  timeFieldBehavior,
  timeInputAttrs,
  timeListAttrs,
  timeListBehavior,
  timeOfMinutes,
  timeOptionAttrs,
  timePlaceholders,
  timeSamples,
  timeSegmentAttrs,
  timeSlots,
  type DatePreset,
  type HourCycle,
  type TimeField,
  type TimeRange,
} from "@zerx-ui/core/date-picker";
import { arrowRight, calendar as calendarGlyph, clock as clockGlyph, close } from "@zerx-ui/core/glyphs";
import {
  useId,
  useRef,
  useState,
  useSyncExternalStore,
  type ComponentPropsWithRef,
  type ReactNode,
  type RefObject,
} from "react";
import { reactProps, useBehavior, useControllable, useMergedRefs, usePresence } from "./adapter.ts";
import { Calendar, type CalendarProps, type CalendarValue, type DateRange } from "./calendar.tsx";
import { Icon } from "./icon.tsx";
import { Popover } from "./popover.tsx";

export type { DatePreset, HourCycle, TimeRange } from "@zerx-ui/core/date-picker";

export interface DatePickerProps
  extends Omit<ComponentPropsWithRef<"div">, "defaultValue" | "onChange" | "id">,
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
    > {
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
}

const subscribeNever = () => () => {};

export function DatePicker({
  mode = "single",
  value: valueProp,
  defaultValue = null,
  onValueChange,
  presets,
  variant = "outline",
  size,
  placeholder,
  disabled,
  clearable = true,
  fitLabel,
  typeable,
  open: openProp,
  defaultOpen = false,
  onOpenChange,
  time: timeProp,
  defaultTime,
  onTimeChange,
  timeRange: rangeProp,
  defaultTimeRange,
  onTimeRangeChange,
  step = 15,
  hourCycle,
  locale,
  numberOfMonths,
  orientation = "auto",
  booked,
  available,
  min,
  max,
  disabledDays,
  dayDetail,
  cellSize,
  showWeekNumber = false,
  weekStartsOn,
  name,
  id: idProp,
  ariaLabel,
  className,
  ref,
  ...props
}: DatePickerProps): ReactNode {
  const today = useSyncExternalStore(subscribeNever, todayDate, utcTodayDate);
  const generated = useId();
  const id = idProp ?? generated;
  const range = mode === "range";
  const [value, setValue] = useControllable(valueProp, defaultValue, onValueChange);
  const hasTime = !range && (timeProp !== undefined || defaultTime !== undefined);
  const hasTimeRange = !range && !hasTime && (rangeProp !== undefined || defaultTimeRange !== undefined);
  const [time, setTime] = useControllable(timeProp, defaultTime ?? null, onTimeChange);
  const [timeRange, setRange] = useControllable(rangeProp, defaultTimeRange ?? null, onTimeRangeChange);
  const [open, setOpen] = useControllable(openProp, defaultOpen, onOpenChange);
  const months = numberOfMonths ?? (range ? 2 : 1);
  const resolveOrientation = () =>
    orientation !== "auto" || (months === 1 && !presets?.length) || typeof window === "undefined"
      ? orientation
      : datePickerOrientation(cellSize ?? (size === "compact" ? 32 : 36), showWeekNumber, !!presets?.length, months);
  const [draft, setDraft] = useState<DateRange | null>(null);
  const [typed, setTyped] = useState<CalendarValue>(null);
  const monthOf = () => startOfMonth(toRange(typed ?? value)?.from ?? todayDate());
  const [month, setMonth] = useState(monthOf);
  const [layout, setLayout] = useState(resolveOrientation);
  const [timeField, setTimeField] = useState<TimeField | null>(null);
  const [wasOpen, setWasOpen] = useState(open);
  if (open !== wasOpen) {
    setWasOpen(open);
    if (open) {
      setMonth(monthOf());
      setLayout(resolveOrientation());
    } else {
      setDraft(null);
      setTyped(null);
    }
  }

  const group = useRef<HTMLDivElement>(null);
  const datePanel = useRef<HTMLDivElement>(null);
  const [behaviorRef, picker] = useBehavior(datePickerBehavior, {
    open,
    disabled,
    onOpenChange: setOpen,
    onClear: () => {
      setDraft(null);
      setTyped(null);
      setValue(null);
      if (hasTime) setTime(null);
      if (hasTimeRange) setRange(null);
    },
  });
  const rootRef = useMergedRefs<HTMLDivElement>(group, behaviorRef, ref);

  function pick(next: CalendarValue): void {
    discardDateDraft(group.current?.querySelector<HTMLInputElement>("[data-kind='date'] input"));
    setTyped(null);
    const result = datePickerPick(next, calendarRestoring(datePanel.current));
    setDraft(result.draft);
    if (result.emit) setValue(result.emit.value);
    if (result.close) picker.current?.closeSoon();
  }

  const parse = (text: string): CalendarValue =>
    range ? parseRangeInput(text, { today, locale }) : parseDateInput(text, { today, locale });

  const label = formatDateLabel({ value, today, locale });
  const hint = placeholder ?? (range ? "Pick dates" : "Pick a date");
  const hasValue = value !== null || (hasTime && !!time) || (hasTimeRange && !!timeRange);
  const showClear = variant === "outline" && clearable && !disabled && hasValue;
  const [initialClear] = useState(showClear);
  const [toggled, setToggled] = useState(false);
  if (showClear !== initialClear && !toggled) setToggled(true);
  const clear = usePresence({ open: showClear, kind: "fade", appear: toggled || !initialClear });

  const fields: TimeField[] = hasTime ? ["time"] : hasTimeRange ? ["start", "end"] : [];
  const valueOf = (field: TimeField) =>
    field === "time" ? time : ((field === "start" ? timeRange?.start : timeRange?.end) ?? null);

  // `fitLabel` 的输入框没有别的内容撑宽,按当前文字量。
  const measure = fitLabel ? (
    typeable && (
      <span data-part="measure" aria-hidden="true">
        {label ?? hint}
      </span>
    )
  ) : (
    <>
      <span data-part="measure" aria-hidden="true">
        {dateLabelSlots({ value, today, locale }, range).map((slot, index) => (
          <span key={index} data-part="slot">
            {slot.map((text) => (
              <span key={text}>{text}</span>
            ))}
          </span>
        ))}
      </span>
      <span data-part="measure" aria-hidden="true">
        {hint}
      </span>
    </>
  );
  const fieldInput = () => group.current?.querySelector<HTMLInputElement>("[data-kind='date'] input");
  const dateIcon = variant === "outline" && (
    <span data-part="icon">
      <Icon glyph={calendarGlyph} />
    </span>
  );
  const attrs = reactProps(datePickerAttrs({ variant, size, disabled, "aria-label": ariaLabel }));
  const segment = { id, open, disabled, typeable };

  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
      <div data-part="highlight" aria-hidden="true" />
      {name && (
        <input
          type="hidden"
          name={name}
          value={datePickerFormValue(value, hasTime ? time : undefined, hasTimeRange ? timeRange : undefined)}
        />
      )}
      {typeable ? (
        <label {...reactProps(dateSegmentAttrs(segment))}>
          {dateIcon}
          <span data-part="sizer">
            {measure}
            <DateInput
              {...reactProps(dateInputAttrs({ ...segment, "aria-label": ariaLabel, labelled: idProp !== undefined }))}
              placeholder={hint}
              text={label ?? ""}
              open={open}
              onOpenChange={setOpen}
              onDraft={(text) => {
                const parsed = text === null ? null : parse(text);
                setTyped(parsed);
                const first = toRange(parsed)?.from;
                if (first) setMonth(startOfMonth(first));
              }}
              onCommit={(text) => {
                setDraft(null);
                const parsed = text ? parse(text) : null;
                if (!text || parsed) setValue(parsed);
              }}
              popup={() => datePanel.current}
            />
          </span>
        </label>
      ) : (
        <button
          type="button"
          {...reactProps(
            dateSegmentAttrs({ ...segment, "aria-label": ariaLabel ? `${ariaLabel}: ${label ?? hint}` : undefined }),
          )}
        >
          {dateIcon}
          <span data-part="sizer">
            {measure}
            <span data-part="value" data-placeholder={label ? undefined : ""}>
              {label ?? hint}
            </span>
          </span>
        </button>
      )}
      {fields.length > 0 && <span data-part="separator" aria-hidden="true" />}
      {fields.map((field) => (
        <TimeSegment
          key={field}
          field={field}
          value={valueOf(field)}
          start={timeRange?.start ?? null}
          step={step}
          locale={locale}
          hourCycle={hourCycle}
          size={size}
          disabled={disabled}
          open={timeField === field}
          onOpenChange={(next) => setTimeField((current) => (next ? field : current === field ? null : current))}
          onCommit={(next) => {
            if (field === "time") setTime(next);
            else setRange(setTimeRange(timeRange, field, next));
          }}
        />
      ))}
      {clear.mounted && (
        <button type="button" {...reactProps(dateClearAttrs())} ref={clear.ref}>
          <Icon glyph={close} />
        </button>
      )}
      <Popover
        shield
        open={open && !disabled}
        onOpenChange={setOpen}
        anchor={() => group.current}
        initialFocus={
          typeable ? undefined : () => datePanel.current?.querySelector<HTMLElement>("[data-part='day'][tabindex='0']")
        }
        returnFocus={() => {
          if (!typeable) return group.current?.querySelector<HTMLElement>("button[data-kind='date']");
          const input = fieldInput();
          return input && quietFocusTarget(input);
        }}
        panel={{ class: "zx-date-picker-popover", size, stacked: range && layout === "vertical" }}
        panelRef={datePanel}
      >
        <div data-part="layout">
          <Calendar
            mode={mode}
            required={!range}
            value={typed ?? draft ?? value}
            onValueChange={pick}
            month={month}
            onMonthChange={setMonth}
            numberOfMonths={months}
            orientation={layout}
            booked={booked}
            available={available}
            disabled={disabledDays}
            min={min}
            max={max}
            dayDetail={dayDetail}
            cellSize={cellSize}
            showWeekNumber={showWeekNumber}
            weekStartsOn={weekStartsOn}
            locale={locale ?? "en-US"}
            size={size}
          />
          {range && !!presets?.length && (
            <Presets
              presets={presets}
              value={value}
              onPick={(next) => {
                setDraft(null);
                setTyped(null);
                setValue(next);
                setMonth(startOfMonth(next.from));
              }}
            />
          )}
        </div>
      </Popover>
    </div>
  );
}

interface DateInputProps extends ComponentPropsWithRef<"input"> {
  text: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onDraft: (text: string | null) => void;
  onCommit: (text: string) => void;
  popup: () => Element | null;
}

function DateInput({ text, open, onOpenChange, onDraft, onCommit, popup, ...props }: DateInputProps): ReactNode {
  const [ref] = useBehavior(dateInputBehavior, { text, open, onOpenChange, onDraft, onCommit, popup });
  return <input {...props} type="text" size={1} autoComplete="off" spellCheck={false} ref={ref} />;
}

function Presets({
  presets,
  value,
  onPick,
}: {
  presets: DatePreset[];
  value: CalendarValue;
  onPick: (range: { from: string; to: string }) => void;
}): ReactNode {
  const [ref] = useBehavior(presetsBehavior, { onPick });
  return (
    <div {...reactProps(presetsAttrs())} ref={ref}>
      <div data-part="highlight" aria-hidden="true" />
      {presets.map((preset) => (
        <button key={preset.label} type="button" {...reactProps(presetAttrs(preset, presetSelected(preset, value)))}>
          {preset.label}
        </button>
      ))}
    </div>
  );
}

interface TimeSegmentProps {
  field: TimeField;
  value: string | null;
  start: string | null;
  step: number;
  locale: string | undefined;
  hourCycle: HourCycle | undefined;
  size: "default" | "compact" | undefined;
  disabled: boolean | undefined;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onCommit: (time: string) => void;
}

function TimeSegment({
  field,
  value,
  start,
  step,
  locale,
  hourCycle,
  size,
  disabled,
  open,
  onOpenChange,
  onCommit,
}: TimeSegmentProps): ReactNode {
  const listId = useId();
  const segment = useRef<HTMLLabelElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const text = value ? formatTime(value, locale, hourCycle) : "";
  const [inputRef] = useBehavior(timeFieldBehavior, {
    value,
    text,
    open,
    after: field === "end" ? start : null,
    onOpenChange,
    onCommit,
    list: () => list.current,
  });
  return (
    <label {...reactProps(timeSegmentAttrs(field))} ref={segment}>
      <span data-part="icon">
        <Icon glyph={field === "end" ? arrowRight : clockGlyph} />
      </span>
      <span data-part="sizer">
        {[...timeSamples(locale, hourCycle), timePlaceholders[field], text].map((sample, index) => (
          <span key={index} data-part="measure" aria-hidden="true">
            {sample}
          </span>
        ))}
        <input
          type="text"
          size={1}
          autoComplete="off"
          spellCheck={false}
          placeholder={timePlaceholders[field]}
          {...reactProps(timeInputAttrs({ field, open, listId, disabled }))}
          ref={inputRef}
        />
      </span>
      {field === "end" && (
        <span data-part="duration">
          {start && value ? formatDuration(minutesOf(value) - minutesOf(start)) : ""}
        </span>
      )}
      <Popover
        shield
        open={open}
        onOpenChange={onOpenChange}
        anchor={() => segment.current}
        hole={() => segment.current?.parentElement}
        panel={{ class: "zx-date-picker-times", size }}
      >
        <TimeList id={listId} field={field} value={value} start={start} step={step} locale={locale} hourCycle={hourCycle} listRef={list} />
      </Popover>
    </label>
  );
}

function TimeList({
  id,
  field,
  value,
  start,
  step,
  locale,
  hourCycle,
  listRef,
}: Pick<TimeSegmentProps, "field" | "value" | "start" | "step" | "locale" | "hourCycle"> & {
  id: string;
  listRef: RefObject<HTMLDivElement | null>;
}): ReactNode {
  const [now] = useState(() => {
    const date = new Date();
    return timeOfMinutes(date.getHours() * 60 + date.getMinutes());
  });
  const slots = field === "end" ? endSlots(start, step, now) : timeSlots(step);
  const fallback = field === "end" ? timeOfMinutes(minutesOf(start ?? now) + 60) : now;
  const samples = [...new Set(timeSamples(locale, hourCycle))];
  const [behaviorRef] = useBehavior(timeListBehavior, { target: value ?? fallback });
  const ref = useMergedRefs<HTMLDivElement>(listRef, behaviorRef);
  return (
    <div data-part="viewport" data-zx-scroll-fade="y">
      <div {...reactProps(timeListAttrs({ id, field, withDuration: field === "end" && !!start }))} ref={ref}>
        <div data-part="highlight" aria-hidden="true" />
        {slots.map((slot) => (
          <div key={slot.time} {...reactProps(timeOptionAttrs(id, slot, slot.time === value))}>
            <span data-part="sizer">
              {samples.map((sample) => (
                <span key={sample} data-part="measure" aria-hidden="true">
                  {sample}
                </span>
              ))}
              <span data-part="time">{formatTime(slot.time, locale, hourCycle)}</span>
            </span>
            {slot.duration !== undefined && !!start && <span data-part="duration">{formatDuration(slot.duration)}</span>}
          </div>
        ))}
      </div>
    </div>
  );
}
