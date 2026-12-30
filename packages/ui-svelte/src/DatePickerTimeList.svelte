<script lang="ts">
  import {
    endSlots,
    formatDuration,
    formatTime,
    minutesOf,
    timeListAttrs,
    timeListBehavior,
    timeOfMinutes,
    timeOptionAttrs,
    timeSamples,
    timeSlots,
    type HourCycle,
    type TimeField,
  } from "@zerx-ui/core/date-picker";
  import type { Attachment } from "svelte/attachments";
  import { behavior } from "./adapter.svelte";

  let {
    id,
    field,
    value,
    start,
    step,
    locale,
    hourCycle,
    onList,
  }: {
    id: string;
    field: TimeField;
    value: string | null;
    start: string | null;
    step: number;
    locale: string | undefined;
    hourCycle: HourCycle | undefined;
    onList: (node: HTMLDivElement) => void;
  } = $props();

  const date = new Date();
  const now = timeOfMinutes(date.getHours() * 60 + date.getMinutes());
  const slots = $derived(field === "end" ? endSlots(start, step, now) : timeSlots(step));
  const fallback = $derived(field === "end" ? timeOfMinutes(minutesOf(start ?? now) + 60) : now);
  const samples = $derived([...new Set(timeSamples(locale, hourCycle))]);
  const scrolling = behavior(timeListBehavior, () => ({ target: value ?? fallback }));
  const attach: Attachment<HTMLDivElement> = (node) => {
    onList(node);
    return scrolling(node);
  };
</script>

<div data-part="viewport" data-zx-scroll-fade="y">
  <div {...timeListAttrs({ id, field, withDuration: field === "end" && !!start })} {@attach attach}>
    <div data-part="highlight" aria-hidden="true"></div>
    {#each slots as slot (slot.time)}
      <div {...timeOptionAttrs(id, slot, slot.time === value)}>
        <span data-part="sizer">
          {#each samples as sample (sample)}
            <span data-part="measure" aria-hidden="true">{sample}</span>
          {/each}
          <span data-part="time">{formatTime(slot.time, locale, hourCycle)}</span>
        </span>
        {#if slot.duration !== undefined && !!start}<span data-part="duration">{formatDuration(slot.duration)}</span>{/if}
      </div>
    {/each}
  </div>
</div>
