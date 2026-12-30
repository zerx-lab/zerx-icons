import { cx } from "@zerx-ui/core/attrs";
import { startOfMonth, todayDate, toRange } from "@zerx-ui/core/date";
import {
  calendarRestoring,
  dateClearAttrs,
  dateInputAttrs,
  dateInputBehavior,
  dateLabelSlots,
  datePickerAttrs,
  datePickerBehavior,
  datePickerFormValue,
  datePickerOrientation,
  datePickerPick,
  dateSegmentAttrs,
  discardDateDraft,
  endSlots,
  formatDateLabel,
  formatDuration,
  formatTime,
  minutesOf,
  parseDateInput,
  parseRangeInput,
  presetAttrs,
  presetSelected,
  presetsAttrs,
  presetsBehavior,
  quietFocusTarget,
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
  batch,
  createComputed,
  createMemo,
  createSignal,
  createUniqueId,
  For,
  Index,
  on,
  Show,
  splitProps,
  untrack,
  type JSX,
} from "solid-js";
import { isServer } from "solid-js/web";
import { createBehavior, createControllable, createPresence, domAttrs, mergeRefs } from "./adapter.ts";
import { Calendar, createToday, type CalendarProps, type CalendarValue, type DateRange } from "./calendar.tsx";
import { Icon } from "./icon.tsx";
import { Popover } from "./popover.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/date-picker.css";

export type { DatePreset, HourCycle, TimeRange } from "@zerx-ui/core/date-picker";

export type DatePickerProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "children" | "onChange" | "id"> &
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
  };

export function DatePicker(props: DatePickerProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "mode",
    "value",
    "defaultValue",
    "onValueChange",
    "presets",
    "variant",
    "size",
    "placeholder",
    "disabled",
    "clearable",
    "fitLabel",
    "typeable",
    "open",
    "defaultOpen",
    "onOpenChange",
    "time",
    "defaultTime",
    "onTimeChange",
    "timeRange",
    "defaultTimeRange",
    "onTimeRangeChange",
    "step",
    "hourCycle",
    "locale",
    "numberOfMonths",
    "orientation",
    "booked",
    "available",
    "min",
    "max",
    "disabledDays",
    "dayDetail",
    "cellSize",
    "showWeekNumber",
    "weekStartsOn",
    "name",
    "id",
    "ariaLabel",
    "class",
    "ref",
  ]);
  const today = createToday();
  const generated = createUniqueId();
  const id = () => local.id ?? generated;
  const mode = () => local.mode ?? "single";
  const range = () => mode() === "range";
  const variant = () => local.variant ?? "outline";
  const [value, setValue] = createControllable<CalendarValue>(
    () => local.value,
    local.defaultValue ?? null,
    (next) => local.onValueChange?.(next),
  );
  const hasTime = () => !range() && (local.time !== undefined || local.defaultTime !== undefined);
  const hasTimeRange = () =>
    !range() && !hasTime() && (local.timeRange !== undefined || local.defaultTimeRange !== undefined);
  const [time, setTime] = createControllable<string | null>(
    () => local.time,
    local.defaultTime ?? null,
    (next) => local.onTimeChange?.(next),
  );
  const [timeRange, setRange] = createControllable<TimeRange | null>(
    () => local.timeRange,
    local.defaultTimeRange ?? null,
    (next) => local.onTimeRangeChange?.(next),
  );
  const [open, setOpen] = createControllable<boolean>(
    () => local.open,
    local.defaultOpen ?? false,
    (next) => local.onOpenChange?.(next),
  );
  const months = () => local.numberOfMonths ?? (range() ? 2 : 1);
  const resolveOrientation = () => {
    const orientation = local.orientation ?? "auto";
    return orientation !== "auto" || (months() === 1 && !local.presets?.length) || isServer
      ? orientation
      : datePickerOrientation(
          local.cellSize ?? (local.size === "compact" ? 32 : 36),
          local.showWeekNumber ?? false,
          !!local.presets?.length,
          months(),
        );
  };
  const [draft, setDraft] = createSignal<DateRange | null>(null);
  const [typed, setTyped] = createSignal<CalendarValue>(null);
  const monthOf = () => startOfMonth(toRange(typed() ?? value())?.from ?? todayDate());
  const [month, setMonth] = createSignal(untrack(monthOf));
  const [layout, setLayout] = createSignal(untrack(resolveOrientation));
  const [timeField, setTimeField] = createSignal<TimeField | null>(null);
  // 在渲染之前对齐:弹层挂上时月份和排列方向已经是这次打开的。
  createComputed(
    on(
      open,
      (isOpen) => {
        if (isOpen) {
          setMonth(monthOf());
          setLayout(resolveOrientation());
        } else {
          setDraft(null);
          setTyped(null);
        }
      },
      { defer: true },
    ),
  );

  let group: HTMLDivElement | undefined;
  let datePanel: HTMLDivElement | null = null;
  const picker = createBehavior(datePickerBehavior, () => ({
    open: open(),
    disabled: local.disabled,
    onOpenChange: setOpen,
    onClear: () =>
      batch(() => {
        setDraft(null);
        setTyped(null);
        setValue(null);
        if (hasTime()) setTime(null);
        if (hasTimeRange()) setRange(null);
      }),
  }));

  function pick(next: CalendarValue): void {
    discardDateDraft(fieldInput());
    const result = datePickerPick(next, calendarRestoring(datePanel));
    batch(() => {
      setTyped(null);
      setDraft(result.draft);
      if (result.emit) setValue(result.emit.value);
      if (result.close) picker.handle()?.closeSoon();
    });
  }

  const parse = (text: string): CalendarValue =>
    range()
      ? parseRangeInput(text, { today: today(), locale: local.locale })
      : parseDateInput(text, { today: today(), locale: local.locale });

  const label = createMemo(() => formatDateLabel({ value: value(), today: today(), locale: local.locale }));
  const hint = () => local.placeholder ?? (range() ? "Pick dates" : "Pick a date");
  const showClear = createMemo(
    () =>
      variant() === "outline" &&
      (local.clearable ?? true) &&
      !local.disabled &&
      (value() !== null || (hasTime() && !!time()) || (hasTimeRange() && !!timeRange())),
  );
  const initialClear = untrack(showClear);
  let toggled = false;
  createComputed(() => {
    if (showClear() !== initialClear) toggled = true;
  });
  const clear = createPresence(showClear, () => ({ kind: "fade", appear: toggled || !initialClear }));

  const fields = createMemo<TimeField[]>(() => (hasTime() ? ["time"] : hasTimeRange() ? ["start", "end"] : []));
  const valueOf = (field: TimeField) =>
    field === "time" ? time() : ((field === "start" ? timeRange()?.start : timeRange()?.end) ?? null);

  // `fitLabel` 的输入框没有别的内容撑宽,按当前文字量。
  const Measure = () => (
    <Show
      when={local.fitLabel}
      fallback={
        <>
          <span data-part="measure" aria-hidden="true">
            <Index each={dateLabelSlots({ value: value(), today: today(), locale: local.locale }, range())}>
              {(slot) => (
                <span data-part="slot">
                  <For each={slot()}>{(text) => <span>{text}</span>}</For>
                </span>
              )}
            </Index>
          </span>
          <span data-part="measure" aria-hidden="true">
            {hint()}
          </span>
        </>
      }
    >
      <Show when={local.typeable}>
        <span data-part="measure" aria-hidden="true">
          {label() ?? hint()}
        </span>
      </Show>
    </Show>
  );
  const fieldInput = () => group?.querySelector<HTMLInputElement>("[data-kind='date'] input");
  const DateIcon = () => (
    <Show when={variant() === "outline"}>
      <span data-part="icon">
        <Icon glyph={calendarGlyph} />
      </span>
    </Show>
  );
  const attrs = () =>
    domAttrs(
      datePickerAttrs({
        variant: variant(),
        size: local.size,
        disabled: local.disabled,
        "aria-label": local.ariaLabel,
      }),
    );
  const segment = () => ({ id: id(), open: open(), disabled: local.disabled, typeable: local.typeable });

  return (
    <div
      {...rest}
      {...attrs()}
      class={cx(attrs().class, local.class)}
      ref={mergeRefs((node: HTMLDivElement) => {
        group = node;
        picker.ref(node);
      }, local.ref)}
    >
      <div data-part="highlight" aria-hidden="true" />
      <Show when={local.name}>
        <input
          type="hidden"
          name={local.name}
          value={datePickerFormValue(
            value(),
            hasTime() ? time() : undefined,
            hasTimeRange() ? timeRange() : undefined,
          )}
        />
      </Show>
      <Show
        when={local.typeable}
        fallback={
          <button
            type="button"
            {...domAttrs(
              dateSegmentAttrs({
                ...segment(),
                "aria-label": local.ariaLabel ? `${local.ariaLabel}: ${label() ?? hint()}` : undefined,
              }),
            )}
          >
            <DateIcon />
            <span data-part="sizer">
              <Measure />
              <span data-part="value" data-placeholder={label() ? undefined : ""}>
                {label() ?? hint()}
              </span>
            </span>
          </button>
        }
      >
        <label {...domAttrs(dateSegmentAttrs(segment()))}>
          <DateIcon />
          <span data-part="sizer">
            <Measure />
            <DateInput
              {...domAttrs(
                dateInputAttrs({ ...segment(), "aria-label": local.ariaLabel, labelled: local.id !== undefined }),
              )}
              placeholder={hint()}
              text={label() ?? ""}
              open={open()}
              onOpenChange={setOpen}
              onDraft={(text) => {
                const parsed = text === null ? null : parse(text);
                batch(() => {
                  setTyped(parsed);
                  const first = toRange(parsed)?.from;
                  if (first) setMonth(startOfMonth(first));
                });
              }}
              onCommit={(text) => {
                const parsed = text ? parse(text) : null;
                batch(() => {
                  setDraft(null);
                  if (!text || parsed) setValue(parsed);
                });
              }}
              popup={() => datePanel}
            />
          </span>
        </label>
      </Show>
      <Show when={fields().length > 0}>
        <span data-part="separator" aria-hidden="true" />
      </Show>
      <For each={fields()}>
        {(field) => (
          <TimeSegment
            field={field}
            value={valueOf(field)}
            start={timeRange()?.start ?? null}
            step={local.step ?? 15}
            locale={local.locale}
            hourCycle={local.hourCycle}
            size={local.size}
            disabled={local.disabled}
            open={timeField() === field}
            onOpenChange={(next) => setTimeField((current) => (next ? field : current === field ? null : current))}
            onCommit={(next) => {
              if (field === "time") setTime(next);
              else setRange(setTimeRange(timeRange(), field, next));
            }}
          />
        )}
      </For>
      <Show when={clear.mounted()}>
        <button type="button" {...domAttrs(dateClearAttrs())} ref={clear.ref}>
          <Icon glyph={close} />
        </button>
      </Show>
      <Popover
        shield
        open={open() && !local.disabled}
        onOpenChange={setOpen}
        anchor={() => group}
        initialFocus={
          local.typeable
            ? undefined
            : () => datePanel?.querySelector<HTMLElement>("[data-part='day'][tabindex='0']")
        }
        returnFocus={() => {
          if (!local.typeable) return group?.querySelector<HTMLElement>("button[data-kind='date']");
          const input = fieldInput();
          return input && quietFocusTarget(input);
        }}
        panel={{ class: "zx-date-picker-popover", size: local.size, stacked: range() && layout() === "vertical" }}
        panelRef={(node) => (datePanel = node)}
      >
        <div data-part="layout">
          <Calendar
            mode={mode()}
            required={!range()}
            value={typed() ?? draft() ?? value()}
            onValueChange={pick}
            month={month()}
            onMonthChange={setMonth}
            numberOfMonths={months()}
            orientation={layout()}
            booked={local.booked}
            available={local.available}
            disabled={local.disabledDays}
            min={local.min}
            max={local.max}
            dayDetail={local.dayDetail}
            cellSize={local.cellSize}
            showWeekNumber={local.showWeekNumber ?? false}
            weekStartsOn={local.weekStartsOn}
            locale={local.locale ?? "en-US"}
            size={local.size}
          />
          <Show when={range() && !!local.presets?.length}>
            <Presets
              presets={local.presets ?? []}
              value={value()}
              onPick={(next) => {
                batch(() => {
                  setDraft(null);
                  setTyped(null);
                  setValue(next);
                  setMonth(startOfMonth(next.from));
                });
              }}
            />
          </Show>
        </div>
      </Popover>
    </div>
  );
}

type DateInputProps = JSX.InputHTMLAttributes<HTMLInputElement> & {
  text: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onDraft: (text: string | null) => void;
  onCommit: (text: string) => void;
  popup: () => Element | null;
};

function DateInput(props: DateInputProps): JSX.Element {
  const [local, rest] = splitProps(props, ["text", "open", "onOpenChange", "onDraft", "onCommit", "popup"]);
  const behavior = createBehavior(dateInputBehavior, () => ({
    text: local.text,
    open: local.open,
    onOpenChange: local.onOpenChange,
    onDraft: local.onDraft,
    onCommit: local.onCommit,
    popup: local.popup,
  }));
  return <input {...rest} type="text" size={1} autocomplete="off" spellcheck={false} ref={behavior.ref} />;
}

function Presets(props: {
  presets: DatePreset[];
  value: CalendarValue;
  onPick: (range: { from: string; to: string }) => void;
}): JSX.Element {
  const behavior = createBehavior(presetsBehavior, () => ({ onPick: props.onPick }));
  return (
    <div {...domAttrs(presetsAttrs())} ref={behavior.ref}>
      <div data-part="highlight" aria-hidden="true" />
      <For each={props.presets}>
        {(preset) => (
          <button type="button" {...domAttrs(presetAttrs(preset, presetSelected(preset, props.value)))}>
            {preset.label}
          </button>
        )}
      </For>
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

function TimeSegment(props: TimeSegmentProps): JSX.Element {
  const listId = createUniqueId();
  let segment: HTMLLabelElement | undefined;
  let list: HTMLDivElement | undefined;
  const text = () => (props.value ? formatTime(props.value, props.locale, props.hourCycle) : "");
  const behavior = createBehavior(timeFieldBehavior, () => ({
    value: props.value,
    text: text(),
    open: props.open,
    after: props.field === "end" ? props.start : null,
    onOpenChange: props.onOpenChange,
    onCommit: props.onCommit,
    list: () => list ?? null,
  }));
  return (
    <label {...domAttrs(timeSegmentAttrs(props.field))} ref={segment}>
      <span data-part="icon">
        <Icon glyph={props.field === "end" ? arrowRight : clockGlyph} />
      </span>
      <span data-part="sizer">
        <Index each={[...timeSamples(props.locale, props.hourCycle), timePlaceholders[props.field], text()]}>
          {(sample) => (
            <span data-part="measure" aria-hidden="true">
              {sample()}
            </span>
          )}
        </Index>
        <input
          type="text"
          size={1}
          autocomplete="off"
          spellcheck={false}
          placeholder={timePlaceholders[props.field]}
          {...domAttrs(timeInputAttrs({ field: props.field, open: props.open, listId, disabled: props.disabled }))}
          ref={behavior.ref}
        />
      </span>
      <Show when={props.field === "end"}>
        <span data-part="duration">
          {props.start && props.value ? formatDuration(minutesOf(props.value) - minutesOf(props.start)) : ""}
        </span>
      </Show>
      <Popover
        shield
        open={props.open}
        onOpenChange={props.onOpenChange}
        anchor={() => segment}
        hole={() => segment?.parentElement}
        panel={{ class: "zx-date-picker-times", size: props.size }}
      >
        <TimeList
          id={listId}
          field={props.field}
          value={props.value}
          start={props.start}
          step={props.step}
          locale={props.locale}
          hourCycle={props.hourCycle}
          listRef={(node) => (list = node)}
        />
      </Popover>
    </label>
  );
}

function TimeList(
  props: Pick<TimeSegmentProps, "field" | "value" | "start" | "step" | "locale" | "hourCycle"> & {
    id: string;
    listRef: (node: HTMLDivElement) => void;
  },
): JSX.Element {
  const date = new Date();
  const now = timeOfMinutes(date.getHours() * 60 + date.getMinutes());
  const slots = createMemo(
    () =>
      new Map(
        (props.field === "end" ? endSlots(props.start, props.step, now) : timeSlots(props.step)).map((slot) => [
          slot.time,
          slot,
        ]),
      ),
  );
  const fallback = () => (props.field === "end" ? timeOfMinutes(minutesOf(props.start ?? now) + 60) : now);
  const samples = createMemo(() => [...new Set(timeSamples(props.locale, props.hourCycle))]);
  const behavior = createBehavior(timeListBehavior, () => ({ target: props.value ?? fallback() }));
  return (
    <div data-part="viewport" data-zx-scroll-fade="y">
      <div
        {...domAttrs(
          timeListAttrs({ id: props.id, field: props.field, withDuration: props.field === "end" && !!props.start }),
        )}
        ref={mergeRefs(behavior.ref, props.listRef)}
      >
        <div data-part="highlight" aria-hidden="true" />
        <For each={[...slots().keys()]}>
          {(time) => {
            const duration = () => slots().get(time)?.duration;
            return (
              <div {...domAttrs(timeOptionAttrs(props.id, { time }, time === props.value))}>
                <span data-part="sizer">
                  <Index each={samples()}>
                    {(sample) => (
                      <span data-part="measure" aria-hidden="true">
                        {sample()}
                      </span>
                    )}
                  </Index>
                  <span data-part="time">{formatTime(time, props.locale, props.hourCycle)}</span>
                </span>
                <Show when={duration() !== undefined && !!props.start}>
                  <span data-part="duration">{formatDuration(duration() as number)}</span>
                </Show>
              </div>
            );
          }}
        </For>
      </div>
    </div>
  );
}
