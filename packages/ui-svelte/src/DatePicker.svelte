<script lang="ts">
  import type { CalendarValue, DateRange } from "@zerx-ui/core/calendar";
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
    formatDateLabel,
    parseDateInput,
    parseRangeInput,
    presetAttrs,
    presetSelected,
    presetsAttrs,
    presetsBehavior,
    quietFocusTarget,
    setTimeRange,
    type TimeField,
    type TimeRange,
  } from "@zerx-ui/core/date-picker";
  import { calendar as calendarGlyph, close } from "@zerx-ui/core/glyphs";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/date-picker.css";
  import { untrack } from "svelte";
  import type { Attachment } from "svelte/attachments";
  import { behavior, controllable, createPresence } from "./adapter.svelte";
  import Calendar from "./Calendar.svelte";
  import type { DatePickerProps } from "./date-picker";
  import DatePickerTimeSegment from "./DatePickerTimeSegment.svelte";
  import Icon from "./Icon.svelte";
  import Popover from "./Popover.svelte";
  import { createToday } from "./today.svelte";

  let {
    mode = "single",
    value = $bindable(),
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
    open = $bindable(),
    defaultOpen = false,
    onOpenChange,
    time = $bindable(),
    defaultTime,
    onTimeChange,
    timeRange = $bindable(),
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
    class: className,
    ref = $bindable(),
    ...rest
  }: DatePickerProps = $props();

  const today = createToday();
  const uid = $props.id();
  const id = $derived(idProp ?? `zx-${uid}`);
  const range = $derived(mode === "range");

  const initial = untrack(() => ({
    value: defaultValue,
    open: defaultOpen,
    time: defaultTime ?? null,
    timeRange: defaultTimeRange ?? null,
  }));
  const selected = controllable<CalendarValue>(
    () => value,
    (next) => {
      value = next;
    },
    () => initial.value,
    (next) => onValueChange?.(next),
  );
  const hasTime = $derived(!range && (time !== undefined || defaultTime !== undefined));
  const hasTimeRange = $derived(!range && !hasTime && (timeRange !== undefined || defaultTimeRange !== undefined));
  const clock = controllable<string | null>(
    () => time,
    (next) => {
      time = next;
    },
    () => initial.time,
    (next) => onTimeChange?.(next),
  );
  const span = controllable<TimeRange | null>(
    () => timeRange,
    (next) => {
      timeRange = next;
    },
    () => initial.timeRange,
    (next) => onTimeRangeChange?.(next),
  );
  const opened = controllable(
    () => open,
    (next) => {
      open = next;
    },
    () => initial.open,
    (next) => onOpenChange?.(next),
  );
  const setOpen = (next: boolean) => {
    opened.current = next;
  };

  const months = $derived(numberOfMonths ?? (range ? 2 : 1));
  const resolveOrientation = () =>
    orientation !== "auto" || (months === 1 && !presets?.length) || typeof window === "undefined"
      ? orientation
      : datePickerOrientation(cellSize ?? (size === "compact" ? 32 : 36), showWeekNumber, !!presets?.length, months);
  let draft = $state.raw<DateRange | null>(null);
  let typed = $state.raw<CalendarValue>(null);
  const monthOf = () => startOfMonth(toRange(typed ?? selected.current)?.from ?? todayDate());
  let month = $state(untrack(monthOf));
  let layout = $state(untrack(resolveOrientation));
  let timeField = $state.raw<TimeField | null>(null);

  // 打开时按当前值定月份与排布,关闭时丢掉没提交的拾取和输入。
  let wasOpen = untrack(() => opened.current);
  $effect.pre(() => {
    const next = opened.current;
    if (next === wasOpen) return;
    wasOpen = next;
    untrack(() => {
      if (next) {
        month = monthOf();
        layout = resolveOrientation();
      } else {
        draft = null;
        typed = null;
      }
    });
  });

  let group: HTMLDivElement | null = null;
  let datePanel = $state.raw<HTMLDivElement | null>(null);
  let picker: ReturnType<typeof datePickerBehavior> | null = null;
  const picking = behavior(
    datePickerBehavior,
    () => ({
      open: opened.current,
      disabled,
      onOpenChange: setOpen,
      onClear: () => {
        draft = null;
        typed = null;
        selected.current = null;
        if (hasTime) clock.current = null;
        if (hasTimeRange) span.current = null;
      },
    }),
    {
      onHandle: (handle) => {
        picker = handle;
      },
    },
  );
  const root: Attachment<HTMLDivElement> = (node) => {
    group = node;
    return picking(node);
  };

  const fieldInput = () => group?.querySelector<HTMLInputElement>("[data-kind='date'] input");

  function pick(next: CalendarValue): void {
    discardDateDraft(fieldInput());
    typed = null;
    const result = datePickerPick(next, calendarRestoring(datePanel));
    draft = result.draft;
    if (result.emit) selected.current = result.emit.value;
    if (result.close) picker?.closeSoon();
  }

  const parse = (text: string): CalendarValue =>
    range
      ? parseRangeInput(text, { today: today.current, locale })
      : parseDateInput(text, { today: today.current, locale });

  const label = $derived(formatDateLabel({ value: selected.current, today: today.current, locale }));
  const hint = $derived(placeholder ?? (range ? "Pick dates" : "Pick a date"));
  const hasValue = $derived(selected.current !== null || (hasTime && !!clock.current) || (hasTimeRange && !!span.current));
  const showClear = $derived(variant === "outline" && clearable && !disabled && hasValue);
  const initialClear = untrack(() => showClear);
  let toggled = $state(false);
  $effect.pre(() => {
    if (showClear !== initialClear) toggled = true;
  });
  const clear = createPresence(
    () => showClear,
    () => ({ kind: "fade", appear: toggled || !initialClear }),
  );

  const fields = $derived<TimeField[]>(hasTime ? ["time"] : hasTimeRange ? ["start", "end"] : []);
  const valueOf = (field: TimeField) =>
    field === "time" ? clock.current : ((field === "start" ? span.current?.start : span.current?.end) ?? null);

  const attrs = $derived(datePickerAttrs({ variant, size, disabled, "aria-label": ariaLabel }));
  const segment = $derived({ id, open: opened.current, disabled, typeable });

  const dateInput = behavior(dateInputBehavior, () => ({
    text: label ?? "",
    open: opened.current,
    onOpenChange: setOpen,
    onDraft: (text) => {
      const parsed = text === null ? null : parse(text);
      typed = parsed;
      const first = toRange(parsed)?.from;
      if (first) month = startOfMonth(first);
    },
    onCommit: (text) => {
      draft = null;
      const parsed = text ? parse(text) : null;
      if (!text || parsed) selected.current = parsed;
    },
    popup: () => datePanel,
  }));
  const presetting = behavior(presetsBehavior, () => ({
    onPick: (next) => {
      draft = null;
      typed = null;
      selected.current = next;
      month = startOfMonth(next.from);
    },
  }));
</script>

<!-- `fitLabel` 的输入框没有别的内容撑宽,按当前文字量。 -->
{#snippet measure()}
  {#if fitLabel}
    {#if typeable}<span data-part="measure" aria-hidden="true">{label ?? hint}</span>{/if}
  {:else}
    <span data-part="measure" aria-hidden="true">
      {#each dateLabelSlots({ value: selected.current, today: today.current, locale }, range) as slot, index (index)}
        <span data-part="slot">
          {#each slot as text (text)}<span>{text}</span>{/each}
        </span>
      {/each}
    </span>
    <span data-part="measure" aria-hidden="true">{hint}</span>
  {/if}
{/snippet}

{#snippet dateIcon()}
  {#if variant === "outline"}
    <span data-part="icon"><Icon glyph={calendarGlyph} /></span>
  {/if}
{/snippet}

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach root}>
  <div data-part="highlight" aria-hidden="true"></div>
  {#if name}
    <input
      type="hidden"
      {name}
      value={datePickerFormValue(
        selected.current,
        hasTime ? clock.current : undefined,
        hasTimeRange ? span.current : undefined,
      )}
    />
  {/if}
  {#if typeable}
    <label {...dateSegmentAttrs(segment)}>
      {@render dateIcon()}
      <span data-part="sizer">
        {@render measure()}
        <input
          {...dateInputAttrs({ ...segment, "aria-label": ariaLabel, labelled: idProp !== undefined })}
          placeholder={hint}
          type="text"
          size="1"
          autocomplete="off"
          spellcheck="false"
          {@attach dateInput}
        />
      </span>
    </label>
  {:else}
    <button
      type="button"
      {...dateSegmentAttrs({ ...segment, "aria-label": ariaLabel ? `${ariaLabel}: ${label ?? hint}` : undefined })}
    >
      {@render dateIcon()}
      <span data-part="sizer">
        {@render measure()}
        <span data-part="value" data-placeholder={label ? undefined : ""}>{label ?? hint}</span>
      </span>
    </button>
  {/if}
  {#if fields.length > 0}<span data-part="separator" aria-hidden="true"></span>{/if}
  {#each fields as field (field)}
    <DatePickerTimeSegment
      {field}
      value={valueOf(field)}
      start={span.current?.start ?? null}
      {step}
      {locale}
      {hourCycle}
      {size}
      {disabled}
      open={timeField === field}
      onOpenChange={(next) => (timeField = next ? field : timeField === field ? null : timeField)}
      onCommit={(next) => {
        if (field === "time") clock.current = next;
        else span.current = setTimeRange(span.current, field, next);
      }}
    />
  {/each}
  {#if clear.mounted}
    <button type="button" {...dateClearAttrs()} {@attach clear.attach}>
      <Icon glyph={close} />
    </button>
  {/if}
</div>

<Popover
  shield
  open={opened.current && !disabled}
  onOpenChange={setOpen}
  anchor={() => group}
  initialFocus={typeable
    ? undefined
    : () => datePanel?.querySelector<HTMLElement>("[data-part='day'][tabindex='0']")}
  returnFocus={() => {
    if (!typeable) return group?.querySelector<HTMLElement>("button[data-kind='date']");
    const input = fieldInput();
    return input && quietFocusTarget(input);
  }}
  panel={{ class: "zx-date-picker-popover", size, stacked: range && layout === "vertical" }}
  bind:panelRef={datePanel}
>
  <div data-part="layout">
    <Calendar
      {mode}
      required={!range}
      bind:value={() => typed ?? draft ?? selected.current, (next) => pick(next ?? null)}
      bind:month={() => month, (next) => (month = next ?? month)}
      numberOfMonths={months}
      orientation={layout}
      {booked}
      {available}
      disabled={disabledDays}
      {min}
      {max}
      {dayDetail}
      {cellSize}
      {showWeekNumber}
      {weekStartsOn}
      locale={locale ?? "en-US"}
      {size}
    />
    {#if range && presets?.length}
      <div {...presetsAttrs()} {@attach presetting}>
        <div data-part="highlight" aria-hidden="true"></div>
        {#each presets as preset (preset.label)}
          <button type="button" {...presetAttrs(preset, presetSelected(preset, selected.current))}>{preset.label}</button>
        {/each}
      </div>
    {/if}
  </div>
</Popover>
