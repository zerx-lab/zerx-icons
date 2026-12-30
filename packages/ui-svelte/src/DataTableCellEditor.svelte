<!-- 单元格各类型的编辑器。 -->
<script lang="ts" generics="Row">
  import {
    columnLabel,
    columnOptions,
    columnValue,
    dateKey,
    isEmptyValue,
    valueText,
    writeDate,
    type DataTableLines,
  } from "@zerx-ui/core/data-table";
  import type { CalendarValue } from "@zerx-ui/core/calendar";
  import { mergeProps } from "./adapter.svelte";
  import type { ComboboxItemData } from "./combobox";
  import Combobox from "./Combobox.svelte";
  import ComboboxChips from "./ComboboxChips.svelte";
  import ComboboxContent from "./ComboboxContent.svelte";
  import ComboboxEmpty from "./ComboboxEmpty.svelte";
  import ComboboxInput from "./ComboboxInput.svelte";
  import ComboboxItem from "./ComboboxItem.svelte";
  import ComboboxList from "./ComboboxList.svelte";
  import { badgeDot } from "./data-table-helpers";
  import type { DataTableColumn } from "./data-table-state.svelte";
  import DataTableCellDisplay from "./DataTableCellDisplay.svelte";
  import DatePicker from "./DatePicker.svelte";
  import DropdownContent from "./DropdownContent.svelte";
  import DropdownMenu from "./DropdownMenu.svelte";
  import DropdownTrigger from "./DropdownTrigger.svelte";
  import MenuItem from "./MenuItem.svelte";

  let {
    column,
    row,
    lines,
    onChange,
  }: {
    column: DataTableColumn<Row>;
    row: Row;
    lines: DataTableLines | undefined;
    onChange: (value: unknown) => void;
  } = $props();

  const raw = $derived(columnValue(column, row));

  /* 文本与链接。链接与单行文本静止时显示内容本身(放不下有省略号);文本域一直在(换节点会丢焦点)。
     静止的链接只占链接一个 tab stop。 */
  const text = $derived(column.type === "tags" ? "" : valueText(raw));
  const link = $derived(column.type === "link");
  const single = $derived(lines === undefined || lines === 1);
  let editing = $state(false);
  const resting = $derived(!editing && text !== "" && (link || single));

  /* 数字 */
  const number = $derived(isEmptyValue(raw) ? "" : String(raw));
  const numbers = $derived.by(() => {
    if (column.type !== "number") return [];
    const choices = new Set((column.options ? columnOptions(column) : []).map((option) => Number(option.value)));
    if (number) choices.add(Number(number));
    return [...choices].sort((a, b) => a - b).map((each) => ({ value: String(each), label: String(each) }));
  });
  const parse = (query: string) => Number(query.trim().replace(",", "."));

  /* 标签 */
  const tags = $derived(Array.isArray(raw) ? raw.map(String) : []);
  let created = $state.raw<string[]>([]);
  const tagItems = $derived.by(() => {
    if (column.type !== "tags") return [];
    const list = columnOptions(column).map((option) => ({
      value: option.value,
      label: option.label,
      color: option.color ?? "gray",
    }));
    for (const extra of [...tags, ...created]) {
      if (!list.some((item) => item.value === extra)) list.push({ value: extra, label: extra, color: "gray" });
    }
    return list;
  });
  function createTag(query: string) {
    created = [...created, query];
    return { value: query, label: query, color: "gray" };
  }
</script>

{#snippet option(item: ComboboxItemData)}
  <ComboboxItem value={item.value}>{item.label}</ComboboxItem>
{/snippet}

{#if column.type === "number"}
  <div data-part="editor" data-kind="number">
    <Combobox
      items={numbers}
      bind:value={() => number, (next) => onChange(next === "" ? null : parse(String(next)))}
      filter={(item, query) => item.label.startsWith(query.trim())}
      onCreate={(query) => {
        const next = parse(query);
        return query.trim() && Number.isFinite(next) ? { value: String(next), label: String(next) } : undefined;
      }}
      createLabel={(query) => `Use ${parse(query)}`}
    >
      <ComboboxInput
        variant="borderless"
        placeholder={column.placeholder ?? "Empty"}
        aria-label={columnLabel(column)}
      />
      <ComboboxContent>
        <ComboboxEmpty>Type a number</ComboboxEmpty>
        <ComboboxList renderItem={option} />
      </ComboboxContent>
    </Combobox>
  </div>
{:else if column.type === "tags"}
  <div data-part="editor" data-kind="tags" data-lines={lines}>
    <Combobox
      multiple
      items={tagItems}
      bind:value={() => tags, (next) => onChange(next)}
      onCreate={column.creatable ? createTag : undefined}
    >
      <ComboboxChips variant="borderless" placeholder={column.placeholder ?? ""} aria-label={columnLabel(column)} />
      <ComboboxContent>
        <ComboboxEmpty>No tags match</ComboboxEmpty>
        <ComboboxList renderItem={option} />
      </ComboboxContent>
    </Combobox>
  </div>
{:else if column.type === "select"}
  <div data-part="editor" data-kind="select">
    <DropdownMenu>
      <DropdownTrigger>
        {#snippet child(props)}
          <button
            {...mergeProps(props, {
              type: "button",
              "data-part": "select-trigger",
              "aria-label": `${columnLabel(column)}: ${text || "empty"}`,
            })}
          >
            {#if text}
              <DataTableCellDisplay {column} {row} {lines} />
            {:else}
              <span data-part="placeholder">{column.placeholder ?? "Select"}</span>
            {/if}
          </button>
        {/snippet}
      </DropdownTrigger>
      <DropdownContent width={224} align="start">
        {#each columnOptions(column) as choice (choice.value)}
          {#snippet dot()}
            <span class="zx-data-table-dot" style:background={badgeDot(choice.color)}></span>
          {/snippet}
          <MenuItem
            value={choice.value}
            label={choice.label}
            checked={choice.value === text}
            leading={choice.color ? dot : undefined}
            onSelect={() => onChange(choice.value)}
          />
        {/each}
      </DropdownContent>
    </DropdownMenu>
  </div>
{:else if column.type === "date"}
  <div data-part="editor" data-kind="date">
    <DatePicker
      variant="ghost"
      ariaLabel={columnLabel(column)}
      placeholder={column.placeholder ?? "Pick a date"}
      bind:value={() => dateKey(raw),
      (next: CalendarValue | undefined) => onChange(writeDate(raw, typeof next === "string" ? next : null))}
    />
  </div>
{:else}
  <div data-part="editor" data-kind={link ? "link" : "text"} data-lines={lines}>
    {#if resting}
      <div data-part="cell-content"><DataTableCellDisplay {column} {row} {lines} /></div>
    {/if}
    <textarea
      rows={single ? 1 : 2}
      value={text}
      placeholder={column.placeholder}
      aria-label={columnLabel(column)}
      spellcheck="false"
      data-resting={resting ? "" : undefined}
      tabindex={resting && link ? -1 : undefined}
      onfocus={(event) => {
        // 从静止态进来时光标放到末尾。
        if (resting) event.currentTarget.setSelectionRange(text.length, text.length);
        editing = true;
      }}
      onblur={() => {
        editing = false;
        // 没带协议的链接补 https://。
        if (link && text && !/^[a-z][a-z0-9+.-]*:/i.test(text)) onChange(`https://${text}`);
      }}
      oninput={(event) =>
        onChange(single ? event.currentTarget.value.replaceAll("\n", " ") : event.currentTarget.value)}
    ></textarea>
  </div>
{/if}
