<script lang="ts" generics="Row">
  import {
    chipWidthBehavior,
    columnLabel,
    dateFilterOps,
    filterOptions,
    textFilterOps,
    type DataTableFilter,
    type DataTableFilterValue,
    type DateFilterOp,
    type TextFilterOp,
  } from "@zerx-ui/core/data-table";
  import type { CalendarValue } from "@zerx-ui/core/calendar";
  import { addDays, addMonths, startOfMonth, todayDate } from "@zerx-ui/core/date";
  import { close } from "@zerx-ui/core/glyphs";
  import * as layout from "@zerx-ui/core/primitives/layout";
  import { untrack } from "svelte";
  import { behavior, mergeProps } from "./adapter.svelte";
  import { badgeDot, capital } from "./data-table-helpers";
  import type { DataTableState } from "./data-table-state.svelte";
  import DataTableNumberBound from "./DataTableNumberBound.svelte";
  import DataTableOperator from "./DataTableOperator.svelte";
  import DatePicker from "./DatePicker.svelte";
  import DropdownContent from "./DropdownContent.svelte";
  import DropdownMenu from "./DropdownMenu.svelte";
  import DropdownTrigger from "./DropdownTrigger.svelte";
  import Icon from "./Icon.svelte";
  import MenuItem from "./MenuItem.svelte";
  import Tooltip from "./Tooltip.svelte";

  let {
    table,
    filter,
    exiting,
    arriving,
    onExited,
  }: {
    table: DataTableState<Row>;
    filter: DataTableFilter;
    exiting: boolean;
    /** 随整行一起到来时的序号(进场错开),否则 `undefined`。 */
    arriving: number | undefined;
    onExited: (key: string) => void;
  } = $props();

  /** chip 进场起点与退场终点。 */
  const CHIP_HIDDEN = { opacity: 0, blur: 4, scale: 0.96 };

  const item = behavior(layout.itemBehavior, () => ({
    hidden: CHIP_HIDDEN,
    tier: "moderate" as const,
    // 随整行到来的 chip 由样式按序号错开进场。
    ...(arriving !== undefined && { appear: false }),
    exiting,
    onExitComplete: () => onExited(filter.id),
  }));
  const sizing = behavior(chipWidthBehavior, () => undefined);

  const column = $derived(table.columns.find((each) => each.id === filter.id));
  const label = $derived(column ? columnLabel(column) : "");
  const value = $derived(filter.value);
  const requested = $derived(table.wiring.requestedFilter === filter.id);
  let chip = $state.raw<HTMLDivElement | null>(null);
  let input = $state.raw<HTMLInputElement | null>(null);
  let menuOpen = $state(false);

  // 一次请求只打开一次:文本和数字直接聚焦,选项菜单等 chip 落定后打开,日期不自动弹。
  $effect(() => {
    if (!requested) return;
    return untrack(() => {
      const options = value.kind === "options";
      const timer = setTimeout(
        () => {
          if (options) menuOpen = true;
          else input?.focus();
          table.wiring.requestFilter(null);
        },
        // 错开进场的 chip 再加上它自己的延迟。
        options && chip ? 150 + (parseFloat(getComputedStyle(chip).animationDelay) || 0) * 1000 : 0,
      );
      return () => clearTimeout(timer);
    });
  });

  const update = (next: DataTableFilterValue) => table.setFilter(filter.id, next);

  const textOp = $derived((value.kind === "text" && value.op) || "contains");

  /* 日期 */
  const range = $derived(value.kind === "date" && (value.op ?? "between") === "between");
  const date = $derived.by(() => {
    if (value.kind !== "date") return null;
    if (!range) return value.from ?? null;
    return value.from ? { from: value.from, to: value.to } : null;
  });
  function setDate(next: CalendarValue | undefined): void {
    if (value.kind !== "date") return;
    if (!next || typeof next === "string") update({ ...value, from: next ?? undefined, to: undefined });
    else update({ ...value, from: next.from, to: next.to });
  }
  function datePresets() {
    const today = todayDate();
    const month = startOfMonth(today);
    return [
      { label: "Today", range: { from: today, to: today } },
      { label: "Last 7 days", range: { from: addDays(today, -6), to: today } },
      { label: "Last 30 days", range: { from: addDays(today, -29), to: today } },
      { label: "This month", range: { from: month, to: today } },
      { label: "Last 3 months", range: { from: addMonths(today, -3), to: today } },
      { label: "This year", range: { from: `${today.slice(0, 4)}-01-01`, to: today } },
    ];
  }

  /* 选项 */
  const options = $derived(value.kind === "options" && column ? filterOptions(column, table.data) : []);
  const picked = $derived(value.kind === "options" ? options.filter((option) => value.values.includes(option.value)) : []);
  const many = $derived(picked.length > 1);
  const word = $derived(
    value.kind === "options" && value.op === "is not" ? (many ? "is none of" : "is not") : many ? "is any of" : "is",
  );
  function toggle(option: string): void {
    if (value.kind !== "options") return;
    const values = value.values.includes(option)
      ? value.values.filter((each) => each !== option)
      : [...value.values, option];
    update({ ...value, values });
  }
  const operators = ["is", "is not"] as const;
</script>

{#snippet body()}
  {#if value.kind === "text"}
    <DataTableOperator
      value={textOp}
      choices={textFilterOps}
      onChange={(next) => update({ ...value, op: next as TextFilterOp })}
    />
    {#if textOp !== "is empty" && textOp !== "is not empty"}
      <input
        bind:this={input}
        data-part="input"
        aria-label={`${label} filter text`}
        placeholder="text"
        value={value.query}
        oninput={(event) => update({ ...value, query: event.currentTarget.value })}
      />
    {/if}
  {:else if value.kind === "number"}
    <span data-part="word">from</span>
    <DataTableNumberBound
      bind:ref={input}
      name={`${label} min`}
      placeholder="min"
      value={value.min}
      onChange={(min) => update({ ...value, min })}
    />
    <span data-part="word">to</span>
    <DataTableNumberBound
      name={`${label} max`}
      placeholder="max"
      value={value.max}
      onChange={(max) => update({ ...value, max })}
    />
  {:else if value.kind === "date"}
    <DataTableOperator
      value={value.op ?? "between"}
      choices={dateFilterOps}
      onChange={(next) => update({ ...value, op: next as DateFilterOp })}
    />
    <DatePicker
      variant="ghost"
      typeable
      fitLabel
      mode={range ? "range" : "single"}
      presets={range ? datePresets() : undefined}
      placeholder="any day"
      ariaLabel={`${label} filter date`}
      bind:value={() => date, setDate}
    />
  {:else}
    <DropdownMenu>
      <DropdownTrigger>
        {#snippet child(props)}
          <button {...mergeProps(props, { type: "button", "data-part": "word" })}>{word}</button>
        {/snippet}
      </DropdownTrigger>
      <DropdownContent width={144} align="start">
        {#each operators as choice (choice)}
          <MenuItem
            value={choice}
            label={capital(choice)}
            checked={choice === (value.op ?? "is")}
            onSelect={() => value.kind === "options" && update({ ...value, op: choice })}
          />
        {/each}
      </DropdownContent>
    </DropdownMenu>
    <DropdownMenu bind:open={() => menuOpen, (next) => (menuOpen = !!next)}>
      <DropdownTrigger>
        {#snippet child(props)}
          <button
            {...mergeProps(props, { type: "button", "data-part": "value", "data-empty": picked.length ? undefined : "" })}
          >
            {#if picked.length === 0}
              any
            {:else}
              <span aria-hidden="true">
                {#each picked.filter((option) => option.color).slice(0, 4) as option (option.value)}
                  <span class="zx-data-table-dot" style:background={badgeDot(option.color)}></span>
                {/each}
              </span>
              {many ? `${picked.length} items` : picked[0]?.label}
            {/if}
          </button>
        {/snippet}
      </DropdownTrigger>
      <DropdownContent width={192} multiple>
        {#each options as option (option.value)}
          {#snippet dot()}
            <span class="zx-data-table-dot" style:background={badgeDot(option.color)}></span>
          {/snippet}
          <MenuItem
            value={option.value}
            label={option.label}
            checked={value.values.includes(option.value)}
            closeOnClick={false}
            leading={option.color ? dot : undefined}
            onSelect={() => toggle(option.value)}
          />
        {/each}
      </DropdownContent>
    </DropdownMenu>
  {/if}
{/snippet}

{#if column}
  <div
    bind:this={chip}
    class="zx-data-table-chip"
    role="group"
    aria-label={`${label} filter`}
    data-exiting={exiting ? "" : undefined}
    data-arriving={arriving === undefined ? undefined : ""}
    style:--zx-dt-chip-index={arriving}
    {@attach item}
    {@attach sizing}
  >
    <span data-part="content">
      <span data-part="name">{label}</span>
      {@render body()}
      <Tooltip content="Remove filter">
        {#snippet child(props)}
          <button
            type="button"
            data-part="remove"
            aria-label={`Remove the ${label} filter`}
            onclick={() => table.setFilter(filter.id, null)}
            {...props}
          >
            <Icon glyph={close} />
          </button>
        {/snippet}
      </Tooltip>
    </span>
  </div>
{/if}
