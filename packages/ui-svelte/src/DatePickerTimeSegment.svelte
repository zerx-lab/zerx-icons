<script lang="ts">
  import {
    formatDuration,
    formatTime,
    minutesOf,
    timeFieldBehavior,
    timeInputAttrs,
    timePlaceholders,
    timeSamples,
    timeSegmentAttrs,
    type HourCycle,
    type TimeField,
  } from "@zerx-ui/core/date-picker";
  import { arrowRight, clock } from "@zerx-ui/core/glyphs";
  import { behavior } from "./adapter.svelte";
  import DatePickerTimeList from "./DatePickerTimeList.svelte";
  import Icon from "./Icon.svelte";
  import Popover from "./Popover.svelte";

  let {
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
  }: {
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
  } = $props();

  const uid = $props.id();
  const listId = `zx-${uid}`;
  let segment = $state.raw<HTMLLabelElement | null>(null);
  let list: HTMLDivElement | null = null;
  const text = $derived(value ? formatTime(value, locale, hourCycle) : "");
  const input = behavior(timeFieldBehavior, () => ({
    value,
    text,
    open,
    after: field === "end" ? start : null,
    onOpenChange,
    onCommit,
    list: () => list,
  }));
</script>

<label {...timeSegmentAttrs(field)} bind:this={segment}>
  <span data-part="icon"><Icon glyph={field === "end" ? arrowRight : clock} /></span>
  <span data-part="sizer">
    {#each [...timeSamples(locale, hourCycle), timePlaceholders[field], text] as sample, index (index)}
      <span data-part="measure" aria-hidden="true">{sample}</span>
    {/each}
    <input
      type="text"
      size="1"
      autocomplete="off"
      spellcheck="false"
      placeholder={timePlaceholders[field]}
      {...timeInputAttrs({ field, open, listId, disabled })}
      {@attach input}
    />
  </span>
  {#if field === "end"}
    <span data-part="duration">{start && value ? formatDuration(minutesOf(value) - minutesOf(start)) : ""}</span>
  {/if}
</label>

<Popover
  shield
  {open}
  {onOpenChange}
  anchor={() => segment}
  hole={() => segment?.parentElement}
  panel={{ class: "zx-date-picker-times", size }}
>
  <DatePickerTimeList
    id={listId}
    {field}
    {value}
    {start}
    {step}
    {locale}
    {hourCycle}
    onList={(node) => (list = node)}
  />
</Popover>
