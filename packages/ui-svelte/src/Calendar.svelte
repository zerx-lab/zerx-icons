<script lang="ts">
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
  import { chevronRight } from "@zerx-ui/core/glyphs";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/calendar.css";
  import { untrack } from "svelte";
  import { behavior, controllable, mergeProps } from "./adapter.svelte";
  import Button from "./Button.svelte";
  import type { CalendarProps } from "./calendar";
  import Icon from "./Icon.svelte";
  import { createToday } from "./today.svelte";
  import Tooltip from "./Tooltip.svelte";
  import TooltipGroup from "./TooltipGroup.svelte";

  let {
    mode,
    value = $bindable(),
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
    month = $bindable(),
    defaultMonth,
    onMonthChange,
    startMonth,
    endMonth,
    autoFocus,
    hideNavigation,
    size,
    class: className,
    ref = $bindable(),
    ...rest
  }: CalendarProps = $props();

  const uid = $props.id();
  const id = `zx-${uid}`;
  const local = createToday();
  const today = $derived(todayProp ?? local.current);

  const initialValue = untrack(() => defaultValue);
  const selected = controllable<CalendarValue>(
    () => value,
    (next) => {
      value = next;
    },
    () => initialValue,
    (next) => onValueChange?.(next),
  );
  // `null`:还没翻过页,跟着 `today` 走(水合前后是同一套 UTC 规则)。
  const initialMonth = untrack(() => defaultMonth ?? null);
  const chosen = controllable<string | null>(
    () => month,
    (next) => {
      month = next ?? undefined;
    },
    () => initialMonth,
    (next) => {
      if (next !== null) onMonthChange?.(next);
    },
  );

  const options: CalendarOptions = $derived({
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
  });
  const shownMonth = $derived(calendarMonth(chosen.current ?? today, options));
  let view = $state.raw(initialCalendarView);
  const model = $derived(calendarModel({ ...options, id, value: selected.current, month: shownMonth, view, today }));
  // `style` 单独走 `style:` 指令:整串重写会盖掉行为写在根节点上的变量。
  const root = $derived.by(() => {
    const { style: vars, ...attrs } = model.root;
    return { vars: vars as Record<string, string>, attrs };
  });

  const calendar = behavior(calendarBehavior, () => ({
    ...options,
    value: selected.current,
    month: shownMonth,
    view,
    onValueChange: (next) => {
      selected.current = next;
    },
    onMonthChange: (next) => {
      chosen.current = next;
    },
    onViewChange: (next) => {
      view = next;
    },
  }));

  const directions = ["previous", "next"] as const;
</script>

{#snippet cell(day: CalendarDayModel)}
  <div {...day.cell}>
    {#if day.ghost}<span {...day.ghost}></span>{/if}
    {#if day.band}<span {...day.band}></span>{/if}
    {#if day.button}
      <button {...day.button}>
        <span data-part="number">{day.day}</span>
        {#if day.detail}
          <span data-part="detail" id={day.detailId} data-tone={day.detail.tone}>{day.detail.text}</span>
        {/if}
      </button>
    {/if}
  </div>
{/snippet}

<div
  bind:this={ref}
  {...rest}
  {...root.attrs}
  class={[root.attrs.class, className]}
  style:--zx-calendar-cell={root.vars["--zx-calendar-cell"]}
  style:--zx-calendar-rows={root.vars["--zx-calendar-rows"]}
  {@attach calendar}
>
  {#if !hideNavigation}
    <div data-part="nav">
      <div data-part="nav-highlight" aria-hidden="true"></div>
      <TooltipGroup delayDuration={200}>
        {#each directions as direction (direction)}
          <Tooltip content={calendarNavTooltip(direction)}>
            {#snippet child(props)}
              <Button
                variant="ghost"
                size="icon"
                {...mergeProps(props, {
                  ...calendarNavAttrs(direction, direction === "previous" ? model.previousDisabled : model.nextDisabled),
                })}
              >
                <Icon glyph={chevronRight} />
              </Button>
            {/snippet}
          </Tooltip>
        {/each}
      </TooltipGroup>
    </div>
  {/if}
  <div data-part="months">
    <div data-part="highlight" aria-hidden="true"></div>
    <div data-part="inner-ring" aria-hidden="true"></div>
    <div data-part="focus-ring" aria-hidden="true"></div>
    <div data-part="sticky-weekdays" aria-hidden="true">
      {#if showWeekNumber}<span data-part="week-number"></span>{/if}
      {#each model.weekdays as day (day.long)}
        <span data-part="weekday">{day.short}</span>
      {/each}
    </div>
    <!-- 月份槽按位置保留,里面的标题和周网格按月份换节点,换月动画靠它。 -->
    {#each model.months as each, index (index)}
      <div data-part="month">
        <div data-part="caption">
          {#key each.month}
            <div data-part="title" data-month={each.month} role="status" aria-live="polite">{each.title}</div>
          {/key}
        </div>
        <div data-part="clip">
          {#key each.month}
            <div {...monthGridAttrs(model, each)}>
              <div role="row" data-part="weekdays">
                {#if showWeekNumber}<span role="columnheader" data-part="week-number" aria-label="Week Number"></span>{/if}
                {#each model.weekdays as day (day.long)}
                  <span role="columnheader" data-part="weekday" aria-label={day.long}>{day.short}</span>
                {/each}
              </div>
              <div role="rowgroup" data-part="body">
                {#each each.weeks as week (week.key)}
                  <div role="row" data-part="week">
                    {#if showWeekNumber}<span role="rowheader" data-part="week-number">{week.number}</span>{/if}
                    {#each week.days as day (day.date)}
                      {@render cell(day)}
                    {/each}
                  </div>
                {/each}
              </div>
            </div>
          {/key}
        </div>
      </div>
    {/each}
  </div>
</div>
