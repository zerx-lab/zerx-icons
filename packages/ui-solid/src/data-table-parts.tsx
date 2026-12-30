/** DataTable 的可选部件:标题、搜索、筛选、列菜单、分页、选择栏、保存的视图。 */
import {
  chipWidthBehavior,
  columnLabel,
  dateFilterOps,
  filterOptions,
  pageSizeChoices,
  reorderBehavior,
  rowCountText,
  searchFieldBehavior,
  searchQuery,
  selectionBarBehavior,
  textFilterOps,
  viewRenameBehavior,
  type DataTableFilter,
  type DataTableFilterValue,
  type DataTableLines,
  type DataTableView,
  type DateFilterOp,
  type TextFilterOp,
} from "@zerx-ui/core/data-table";
import { addDays, addMonths, startOfMonth, todayDate } from "@zerx-ui/core/date";
import {
  chevronLeft,
  chevronRight,
  close,
  filter as filterGlyph,
  grip,
  plus,
  search as searchGlyph,
  sliders,
} from "@zerx-ui/core/glyphs";
import { kbdGroupCaps } from "@zerx-ui/core/kbd";
import * as collapse from "@zerx-ui/core/primitives/collapse";
import * as layout from "@zerx-ui/core/primitives/layout";
import { spring } from "@zerx-ui/core/tokens";
import {
  batch,
  children,
  createComputed,
  createEffect,
  createMemo,
  createSignal,
  For,
  on,
  onCleanup,
  onMount,
  Show,
  splitProps,
  Switch,
  Match,
  untrack,
  type JSX,
} from "solid-js";
import { Dynamic } from "solid-js/web";
import { createBehavior, createHeld, createPresence, keepFocus, mergeRefs, Portal } from "./adapter.ts";
import { Button } from "./button.tsx";
import {
  CommandMenu,
  CommandMenuDialog,
  CommandMenuEmpty,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuItem,
  CommandMenuList,
  type CommandMenuItemData,
} from "./command-menu.tsx";
import { badgeDot } from "./data-table-cells.tsx";
import {
  dataTableGutter,
  type DataTableColumn,
  type DataTableState,
  type DataTableViewsState,
} from "./data-table-state.ts";
import { DatePicker } from "./date-picker.tsx";
import {
  DropdownContent,
  DropdownEmpty,
  DropdownLabel,
  DropdownMenu,
  DropdownSearch,
  DropdownSeparator,
  DropdownTrigger,
  MenuItem,
} from "./dropdown.tsx";
import { Icon } from "./icon.tsx";
import { createShortcutMac } from "./kbd.tsx";
import { createExiting } from "./list.ts";
import { Select, SelectContent, SelectItem, SelectTrigger } from "./select.tsx";
import { Tabs, TabsItem, TabsList } from "./tabs.tsx";
import { Tooltip, TooltipGroup } from "./tooltip.tsx";

const gutterStyle = (gutter: number): JSX.CSSProperties => ({ "--zx-dt-gutter": `${gutter}px` });

/* ── 标题 ── */

export interface DataTableTitleProps<Row> {
  table: DataTableState<Row>;
  as?: "h1" | "h2" | "h3";
  size?: "default" | "compact";
  children?: JSX.Element;
}

export function DataTableTitle<Row>(props: DataTableTitleProps<Row>): JSX.Element {
  return (
    <Dynamic
      component={props.as ?? "h1"}
      class="zx-data-table-title"
      data-zx-size={props.size}
      style={gutterStyle(dataTableGutter(props.table))}
    >
      {props.children}
    </Dynamic>
  );
}

/* ── 搜索 ── */

export interface DataTableSearchProps<Row> {
  table: DataTableState<Row>;
  column?: string;
  placeholder?: string;
  collapsible?: boolean;
  width?: number;
  size?: "default" | "compact";
}

export function DataTableSearch<Row>(props: DataTableSearchProps<Row>): JSX.Element {
  const query = createMemo(() => searchQuery(props.table.search));
  const placeholder = () => props.placeholder ?? "Search…";
  const label = () => placeholder().replace(/…$/, "");
  const [expanded, setExpanded] = createSignal(untrack(query) !== "");
  const collapsible = () => props.collapsible ?? true;
  const open = () => !collapsible() || expanded() || query() !== "";
  let input: HTMLInputElement | undefined;
  let button: HTMLButtonElement | undefined;
  const write = (next: string) =>
    props.table.setSearch(props.column === undefined ? next : { column: props.column, query: next });
  const field = createBehavior(searchFieldBehavior, () => ({
    open: open(),
    width: props.width ?? 224,
    onDismiss: () => {
      batch(() => {
        write("");
        setExpanded(false);
      });
      if (collapsible()) requestAnimationFrame(() => button?.focus());
    },
    firstRow: () => props.table.wiring.element?.querySelector<HTMLElement>("tbody tr[data-row-id][tabindex]"),
  }));

  return (
    <div class="zx-data-table-search" data-zx-size={props.size}>
      <div data-part="field" ref={field.ref}>
        <Icon glyph={searchGlyph} />
        <input
          ref={input}
          type="search"
          aria-label={label()}
          placeholder={placeholder()}
          value={query()}
          tabindex={open() ? undefined : -1}
          onInput={(event) => write(event.currentTarget.value)}
          onBlur={() => {
            if (query() === "") setExpanded(false);
          }}
        />
        <Show when={!open()}>
          <Tooltip content={label()}>
            <button
              ref={button}
              type="button"
              aria-label={label()}
              onClick={() => {
                setExpanded(true);
                input?.focus();
              }}
            />
          </Tooltip>
        </Show>
      </div>
    </div>
  );
}

/* ── 筛选 ── */

const addable = <Row,>(table: DataTableState<Row>): DataTableColumn<Row>[] =>
  table.columns.filter(
    (column) => !column.helper && column.filterable !== false && !table.columnFilters.some((each) => each.id === column.id),
  );

/** 「可筛选列」菜单:Filter 按钮与 chip 行末尾的 + 共用。 */
function ColumnPicker<Row>(props: { table: DataTableState<Row>; align: "start" | "end" }): JSX.Element {
  const [query, setQuery] = createSignal("");
  const columns = createMemo(() =>
    addable(props.table).filter((column) => columnLabel(column).toLowerCase().includes(query().trim().toLowerCase())),
  );
  return (
    <DropdownContent width={224} align={props.align}>
      <DropdownSearch placeholder="Filter by…" value={query()} onValueChange={setQuery} />
      <For each={columns()}>
        {(column) => (
          <MenuItem
            value={column.id}
            label={columnLabel(column)}
            icon={column.icon}
            // 这一项会随之消失:等点击事件走完,菜单才收得到它、关得上。
            onSelect={() =>
              queueMicrotask(() =>
                batch(() => {
                  props.table.addFilter(column.id);
                  props.table.setPageIndex(0);
                }),
              )
            }
          />
        )}
      </For>
      <Show when={columns().length === 0}>
        <DropdownEmpty>No columns match</DropdownEmpty>
      </Show>
    </DropdownContent>
  );
}

export interface DataTablePartProps<Row> {
  table: DataTableState<Row>;
  size?: "default" | "compact";
}

export function DataTableFilters<Row>(props: DataTablePartProps<Row>): JSX.Element {
  const count = () => props.table.columnFilters.length;
  const [open, setOpen] = createSignal(false);

  return (
    <Show
      when={count() > 0 && props.table.wiring.chipRows > 0}
      fallback={
        <DropdownMenu open={open()} onOpenChange={setOpen} size={props.size}>
          <Tooltip content="Filter" open={open() ? false : undefined}>
            <DropdownTrigger>
              <Button
                data-zx-size={props.size}
                variant="ghost"
                size="icon"
                aria-label="Filter"
                disabled={addable(props.table).length === 0}
              >
                <Icon glyph={filterGlyph} />
              </Button>
            </DropdownTrigger>
          </Tooltip>
          <ColumnPicker table={props.table} align="end" />
        </DropdownMenu>
      }
    >
      <Tooltip
        content={
          props.table.filtersHidden ? `Show ${count()} ${count() === 1 ? "filter" : "filters"}` : "Hide filters"
        }
      >
        <Button
          class="zx-data-table-filter-button"
          data-zx-size={props.size}
          variant="ghost"
          size="icon"
          active={!props.table.filtersHidden}
          aria-label="Filters"
          aria-pressed={!props.table.filtersHidden}
          onClick={() => props.table.setFiltersHidden(!props.table.filtersHidden)}
        >
          <Icon glyph={filterGlyph} />
          <Show when={props.table.filtersHidden}>
            <span data-part="dot" />
          </Show>
        </Button>
      </Tooltip>
    </Show>
  );
}

const datePresets = () => {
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
};

const capital = (word: string) => word.charAt(0).toUpperCase() + word.slice(1);

function Operator(props: { value: string; choices: readonly string[]; onChange: (op: string) => void }): JSX.Element {
  return (
    <DropdownMenu>
      <DropdownTrigger>
        <button type="button" data-part="word">
          {props.value}
        </button>
      </DropdownTrigger>
      <DropdownContent width={144} align="start">
        <For each={props.choices}>
          {(choice) => (
            <MenuItem
              value={choice}
              label={capital(choice)}
              checked={choice === props.value}
              onSelect={() => props.onChange(choice)}
            />
          )}
        </For>
      </DropdownContent>
    </DropdownMenu>
  );
}

const CHIP_LIST = { tier: "moderate" } as const;
/** chip 进场起点与退场终点。 */
const CHIP_HIDDEN = { opacity: 0, blur: 4, scale: 0.96 };
const filterKey = (filter: DataTableFilter) => filter.id;

/** 筛选值按种类收窄:一列的种类不变。 */
type FilterOf<Kind extends DataTableFilterValue["kind"]> = Extract<DataTableFilterValue, { kind: Kind }>;

interface FilterBodyProps<Row, Kind extends DataTableFilterValue["kind"]> {
  table: DataTableState<Row>;
  column: DataTableColumn<Row>;
  value: FilterOf<Kind>;
  update: (next: DataTableFilterValue) => void;
}

function TextBody<Row>(
  props: FilterBodyProps<Row, "text"> & { inputRef: (node: HTMLInputElement) => void },
): JSX.Element {
  const op = () => props.value.op ?? "contains";
  return (
    <>
      <Operator
        value={op()}
        choices={textFilterOps}
        onChange={(next) => props.update({ ...props.value, op: next as TextFilterOp })}
      />
      <Show when={op() !== "is empty" && op() !== "is not empty"}>
        <input
          ref={props.inputRef}
          data-part="input"
          aria-label={`${columnLabel(props.column)} filter text`}
          placeholder="text"
          value={props.value.query}
          onInput={(event) => props.update({ ...props.value, query: event.currentTarget.value })}
        />
      </Show>
    </>
  );
}

/** 数字边界:保留键入中的文本(`-`、`1.`),解析出数字才写回。 */
function NumberBound(props: {
  inputRef?: (node: HTMLInputElement) => void;
  name: string;
  placeholder: string;
  value: number | undefined;
  onChange: (value: number | undefined) => void;
}): JSX.Element {
  const parse = (text: string) => {
    const number = Number(text.replace(",", "."));
    return text.trim() === "" || Number.isNaN(number) ? undefined : number;
  };
  const shown = () => (props.value === undefined ? "" : String(props.value));
  const [text, setText] = createSignal(untrack(shown));
  createComputed(() => {
    if (parse(text()) !== props.value) setText(shown());
  });
  return (
    <input
      ref={props.inputRef}
      data-part="input"
      inputmode="decimal"
      aria-label={props.name}
      placeholder={props.placeholder}
      value={text()}
      onInput={(event) => {
        const next = event.currentTarget.value;
        batch(() => {
          setText(next);
          props.onChange(parse(next));
        });
      }}
    />
  );
}

function NumberBody<Row>(
  props: FilterBodyProps<Row, "number"> & { inputRef: (node: HTMLInputElement) => void },
): JSX.Element {
  const label = () => columnLabel(props.column);
  return (
    <>
      <span data-part="word">from</span>
      <NumberBound
        inputRef={props.inputRef}
        name={`${label()} min`}
        placeholder="min"
        value={props.value.min}
        onChange={(next) => props.update({ ...props.value, min: next })}
      />
      <span data-part="word">to</span>
      <NumberBound
        name={`${label()} max`}
        placeholder="max"
        value={props.value.max}
        onChange={(next) => props.update({ ...props.value, max: next })}
      />
    </>
  );
}

function DateBody<Row>(props: FilterBodyProps<Row, "date">): JSX.Element {
  const op = () => props.value.op ?? "between";
  const range = () => op() === "between";
  const value = createMemo(() =>
    range()
      ? props.value.from
        ? { from: props.value.from, to: props.value.to }
        : null
      : (props.value.from ?? null),
  );
  return (
    <>
      <Operator
        value={op()}
        choices={dateFilterOps}
        onChange={(next) => props.update({ ...props.value, op: next as DateFilterOp })}
      />
      <DatePicker
        variant="ghost"
        typeable
        fitLabel
        mode={range() ? "range" : "single"}
        presets={range() ? datePresets() : undefined}
        placeholder="any day"
        ariaLabel={`${columnLabel(props.column)} filter date`}
        value={value()}
        onValueChange={(next) => {
          if (next === null || typeof next === "string") {
            props.update({ ...props.value, from: next ?? undefined, to: undefined });
          } else props.update({ ...props.value, from: next.from, to: next.to });
        }}
      />
    </>
  );
}

function OptionsBody<Row>(
  props: FilterBodyProps<Row, "options"> & { menuOpen: boolean; setMenuOpen: (open: boolean) => void },
): JSX.Element {
  const options = createMemo(() => filterOptions(props.column, props.table.data));
  const picked = createMemo(() => options().filter((option) => props.value.values.includes(option.value)));
  const many = () => picked().length > 1;
  const word = () => (props.value.op === "is not" ? (many() ? "is none of" : "is not") : many() ? "is any of" : "is");
  return (
    <>
      <DropdownMenu>
        <DropdownTrigger>
          <button type="button" data-part="word">
            {word()}
          </button>
        </DropdownTrigger>
        <DropdownContent width={144} align="start">
          <For each={["is", "is not"] as const}>
            {(choice) => (
              <MenuItem
                value={choice}
                label={capital(choice)}
                checked={choice === (props.value.op ?? "is")}
                onSelect={() => props.update({ ...props.value, op: choice })}
              />
            )}
          </For>
        </DropdownContent>
      </DropdownMenu>
      <DropdownMenu open={props.menuOpen} onOpenChange={props.setMenuOpen}>
        <DropdownTrigger>
          <button type="button" data-part="value" data-empty={picked().length ? undefined : ""}>
            <Show when={picked().length > 0} fallback="any">
              <span aria-hidden="true">
                <For
                  each={picked()
                    .filter((option) => option.color)
                    .slice(0, 4)}
                >
                  {(option) => <span class="zx-data-table-dot" style={{ background: badgeDot(option.color) }} />}
                </For>
              </span>
              {many() ? `${picked().length} items` : picked()[0]?.label}
            </Show>
          </button>
        </DropdownTrigger>
        <DropdownContent width={192} multiple>
          <For each={options()}>
            {(option) => {
              const checked = () => props.value.values.includes(option.value);
              return (
                <MenuItem
                  value={option.value}
                  label={option.label}
                  checked={checked()}
                  closeOnClick={false}
                  leading={
                    option.color ? (
                      <span class="zx-data-table-dot" style={{ background: badgeDot(option.color) }} />
                    ) : undefined
                  }
                  onSelect={() =>
                    props.update({
                      ...props.value,
                      values: checked()
                        ? props.value.values.filter((each) => each !== option.value)
                        : [...props.value.values, option.value],
                    })
                  }
                />
              );
            }}
          </For>
        </DropdownContent>
      </DropdownMenu>
    </>
  );
}

function Chip<Row>(props: {
  table: DataTableState<Row>;
  column: DataTableColumn<Row>;
  filter: DataTableFilter;
  /** 随整行一起到来时的序号(进场错开),否则 `undefined`。 */
  arriving: number | undefined;
  exiting: boolean;
  onExited: (key: string) => void;
}): JSX.Element {
  const item = createBehavior(layout.itemBehavior, () => ({
    hidden: CHIP_HIDDEN,
    tier: "moderate" as const,
    // 随整行到来的 chip 由样式按序号错开进场。
    ...(props.arriving !== undefined && { appear: false }),
    exiting: props.exiting,
    onExitComplete: () => props.onExited(props.filter.id),
  }));
  const width = createBehavior(chipWidthBehavior, () => undefined);
  const requested = createMemo(() => props.table.wiring.requestedFilter === props.filter.id);
  let chip: HTMLDivElement | undefined;
  let input: HTMLInputElement | undefined;
  const [menuOpen, setMenuOpen] = createSignal(false);
  const kind = createMemo(() => props.filter.value.kind);
  const label = () => columnLabel(props.column);
  const update = (next: DataTableFilterValue) => props.table.setFilter(props.filter.id, next);

  // 一次请求只打开一次:文本和数字直接聚焦,选项菜单等 chip 落定后打开,日期不自动弹。
  createEffect(() => {
    if (!requested()) return;
    const options = untrack(kind) === "options";
    const timer = window.setTimeout(
      () => {
        if (options) setMenuOpen(true);
        else input?.focus();
        props.table.wiring.requestFilter(null);
      },
      // 错开进场的 chip 再加上它自己的延迟。
      options ? 150 + (parseFloat(getComputedStyle(chip as HTMLElement).animationDelay) || 0) * 1000 : 0,
    );
    onCleanup(() => window.clearTimeout(timer));
  });

  const inputRef = (node: HTMLInputElement) => (input = node);
  const shared = {
    get table() {
      return props.table;
    },
    get column() {
      return props.column;
    },
    update,
  };

  return (
    <div
      ref={(node) => {
        chip = node;
        item.ref(node);
        width.ref(node);
      }}
      class="zx-data-table-chip"
      role="group"
      aria-label={`${label()} filter`}
      data-exiting={props.exiting ? "" : undefined}
      data-arriving={props.arriving === undefined ? undefined : ""}
      style={props.arriving === undefined ? undefined : { "--zx-dt-chip-index": props.arriving }}
    >
      <span data-part="content">
        <span data-part="name">{label()}</span>
        <Switch>
          <Match when={kind() === "text"}>
            <TextBody {...shared} value={props.filter.value as FilterOf<"text">} inputRef={inputRef} />
          </Match>
          <Match when={kind() === "number"}>
            <NumberBody {...shared} value={props.filter.value as FilterOf<"number">} inputRef={inputRef} />
          </Match>
          <Match when={kind() === "date"}>
            <DateBody {...shared} value={props.filter.value as FilterOf<"date">} />
          </Match>
          <Match when={kind() === "options"}>
            <OptionsBody
              {...shared}
              value={props.filter.value as FilterOf<"options">}
              menuOpen={menuOpen()}
              setMenuOpen={setMenuOpen}
            />
          </Match>
        </Switch>
        <Tooltip content="Remove filter">
          <button
            type="button"
            data-part="remove"
            aria-label={`Remove the ${label()} filter`}
            onClick={() => props.table.setFilter(props.filter.id, null)}
          >
            <Icon glyph={close} />
          </button>
        </Tooltip>
      </span>
    </div>
  );
}

export type DataTableFilterChipsProps<Row> = DataTablePartProps<Row> & {
  actions?: JSX.Element;
};

export function DataTableFilterChips<Row>(props: DataTableFilterChipsProps<Row>): JSX.Element {
  onMount(() => {
    const wiring = props.table.wiring;
    wiring.setChipRows(1);
    onCleanup(() => wiring.setChipRows(-1));
  });
  const open = createMemo(() => props.table.columnFilters.length > 0 && !props.table.filtersHidden);
  // 退场时内容保持最后的样子。
  const filters = createMemo<DataTableFilter[]>(
    (last) => (open() ? props.table.columnFilters : last),
    untrack(() => props.table.columnFilters),
  );
  // 整行收起分两步:各项先淡出(exit-fast),之后高度再收。
  const [lingering, setLingering] = createSignal(untrack(open));
  createComputed(() => {
    if (open()) setLingering(true);
  });
  createEffect(() => {
    if (open()) return;
    const timer = window.setTimeout(() => setLingering(false), spring.fast.exit * 1000);
    onCleanup(() => window.clearTimeout(timer));
  });
  // 整行刚出现时在场的 chip 错开进场;首次渲染与加进已有行里的不错开。
  const [arriving, setArriving] = createSignal<readonly string[]>([]);
  createComputed(
    on(open, (isOpen) => setArriving(isOpen ? untrack(filters).map(filterKey) : []), { defer: true }),
  );
  const list = createExiting(filters, filterKey);
  const collapsing = createBehavior(collapse.behavior, () => ({ open: open() || lingering(), tier: "moderate" as const }));
  const items = createBehavior(layout.behavior, () => CHIP_LIST);
  const [adding, setAdding] = createSignal(false);
  const actions = children(() => props.actions);

  return (
    <div
      class="zx-data-table-chips"
      data-zx-size={props.size}
      data-part="collapse"
      data-closing={!open() && lingering() ? "" : undefined}
      ref={collapsing.ref}
      style={gutterStyle(dataTableGutter(props.table))}
    >
      <div data-part="collapse-content">
        <div data-part="list" class="zx-reveal-product-subtle" data-zx-layout="" ref={items.ref}>
          <For each={list.keys()}>
            {(key) => {
              const entry = list.entry(key);
              const column = createMemo(() => props.table.columns.find((each) => each.id === key));
              return (
                <Show when={column()}>
                  {(found) => (
                    <Chip
                      table={props.table}
                      column={found()}
                      filter={entry().item}
                      exiting={entry().exiting}
                      arriving={arriving().includes(key) ? arriving().indexOf(key) : undefined}
                      onExited={list.remove}
                    />
                  )}
                </Show>
              );
            }}
          </For>
          <Show when={addable(props.table).length > 0}>
            <DropdownMenu open={adding()} onOpenChange={setAdding}>
              <Tooltip content="Add filter" open={adding() ? false : undefined}>
                <DropdownTrigger>
                  <Button
                    variant="ghost"
                    size="icon"
                    aria-label="Add filter"
                    data-arriving={arriving().length ? "" : undefined}
                    style={arriving().length ? { "--zx-dt-chip-index": arriving().length - 1 } : undefined}
                  >
                    <Icon glyph={plus} />
                  </Button>
                </DropdownTrigger>
              </Tooltip>
              <ColumnPicker table={props.table} align="start" />
            </DropdownMenu>
          </Show>
          {actions()}
        </div>
      </div>
    </div>
  );
}

/* ── Columns 菜单 ── */

export type DataTableViewOptionsProps<Row> = DataTablePartProps<Row> & {
  label?: string;
};

export function DataTableViewOptions<Row>(props: DataTableViewOptionsProps<Row>): JSX.Element {
  const [open, setOpen] = createSignal(false);
  const label = () => props.label ?? "Columns";
  const data = createMemo(() => props.table.columns.filter((column) => !column.helper));
  const listed = keepFocus(createMemo(() => data().filter((column) => column.hideable !== false)));
  const wrappable = createMemo(() => data().filter((column) => column.lines !== undefined));
  const wrapped = () =>
    wrappable().length > 0 && wrappable().every((column) => props.table.linesOf(column) === "wrap");
  const reorder = createBehavior(reorderBehavior, () => ({
    items: "[data-reorder-id]",
    axis: "y" as const,
    handle: ".zx-data-table-grip",
    keys: true,
    onMove: props.table.moveColumn,
  }));

  function wrap(next: boolean): void {
    const lines: Record<string, DataTableLines> = { ...props.table.columnLines };
    for (const column of wrappable()) {
      lines[column.id] = next ? "wrap" : column.lines === "wrap" ? 1 : (column.lines as DataTableLines);
    }
    props.table.setColumnLines(lines);
  }

  return (
    <DropdownMenu open={open()} onOpenChange={setOpen} size={props.size}>
      <Tooltip content={label()} open={open() ? false : undefined}>
        <DropdownTrigger>
          <Button data-zx-size={props.size} variant="ghost" size="icon" aria-label={label()}>
            <Icon glyph={sliders} />
          </Button>
        </DropdownTrigger>
      </Tooltip>
      <DropdownContent align="end" width={224} multiple ref={reorder.ref}>
        <Show when={wrappable().length > 0}>
          <MenuItem
            value="__wrap"
            label="Wrap text"
            checked={wrapped()}
            closeOnClick={false}
            onSelect={() => wrap(!wrapped())}
          />
          <DropdownSeparator />
        </Show>
        <DropdownLabel>{label()}</DropdownLabel>
        <For each={listed()}>
          {(column) => {
            const visible = () => props.table.columnVisibility[column.id] !== false;
            return (
              <MenuItem
                value={column.id}
                label={columnLabel(column)}
                icon={column.icon}
                checked={visible()}
                closeOnClick={false}
                data-reorder-id={column.id}
                leading={
                  <span class="zx-data-table-grip" aria-hidden="true">
                    <Icon glyph={grip} />
                  </span>
                }
                onSelect={() =>
                  props.table.setColumnVisibility({ ...props.table.columnVisibility, [column.id]: !visible() })
                }
              />
            );
          }}
        </For>
      </DropdownContent>
    </DropdownMenu>
  );
}

/* ── 分页 ── */

export type DataTablePaginationProps<Row> = DataTablePartProps<Row> & {
  pageSizes?: number[];
};

const defaultPageSizes = [10, 20, 50];

export function DataTablePagination<Row>(props: DataTablePaginationProps<Row>): JSX.Element {
  const choices = createMemo(() => pageSizeChoices(props.pageSizes ?? defaultPageSizes, props.table.pageSize));
  return (
    <div class="zx-data-table-pagination" data-zx-size={props.size}>
      <div data-part="count" aria-live="polite">
        {rowCountText(
          props.table.selectedTop.length,
          props.table.pageNodes.length,
          props.table.total,
          props.table.pageCount,
        )}
      </div>
      <div data-part="controls">
        <Show when={choices().length > 0}>
          <div data-part="group">
            <span>Rows per page</span>
            <Select
              value={String(props.table.pageSize)}
              onValueChange={(next) => props.table.setPageSize(Number(next))}
              size={props.size}
            >
              <SelectTrigger variant="borderless" aria-label="Rows per page" />
              <SelectContent>
                <For each={choices()}>{(choice) => <SelectItem value={String(choice)} label={String(choice)} />}</For>
              </SelectContent>
            </Select>
          </div>
        </Show>
        <div data-part="group">
          <span>
            Page {props.table.pageIndex + 1} of {props.table.pageCount}
          </span>
          <TooltipGroup>
            <Tooltip content="Previous page">
              <Button
                data-part="nav"
                variant="ghost"
                size="icon"
                aria-label="Previous page"
                disabled={props.table.pageIndex <= 0}
                onClick={() => props.table.setPageIndex(props.table.pageIndex - 1)}
              >
                <Icon glyph={chevronLeft} />
              </Button>
            </Tooltip>
            <Tooltip content="Next page">
              <Button
                data-part="nav"
                variant="ghost"
                size="icon"
                aria-label="Next page"
                disabled={props.table.pageIndex >= props.table.pageCount - 1}
                onClick={() => props.table.setPageIndex(props.table.pageIndex + 1)}
              >
                <Icon glyph={chevronRight} />
              </Button>
            </Tooltip>
          </TooltipGroup>
        </div>
      </div>
    </div>
  );
}

/* ── 选择栏 ── */

export type DataTableSelectionBarProps<Row> = DataTablePartProps<Row> & {
  actions?: CommandMenuItemData[] | ((rows: Row[]) => CommandMenuItemData[]);
  shortcut?: string | null;
  placeholder?: string;
};

export function DataTableSelectionBar<Row>(props: DataTableSelectionBarProps<Row>): JSX.Element {
  const count = () => props.table.selectedTop.length;
  // 退场期间保留最后的数字。
  const shown = createMemo<number>((previous) => (count() > 0 ? count() : previous), untrack(count));
  const [inView, setInView] = createSignal(false);
  const [menu, setMenu] = createSignal(false);
  let byPointer = false;
  const shortcut = () => (props.shortcut === undefined ? "mod+k" : props.shortcut);
  const mac = createShortcutMac();
  const caps = () => {
    const keys = shortcut();
    return keys ? kbdGroupCaps(keys, mac()) : undefined;
  };
  const presence = createPresence(
    () => count() > 0 && inView(),
    () => ({ kind: "popup", tier: "moderate", side: "top", distance: 8 }),
  );
  const bar = createBehavior(selectionBarBehavior, () => ({
    anchor: () => props.table.wiring.element,
    onVisibleChange: setInView,
    count: shown(),
  }));
  const items = createMemo(() => {
    const actions = props.actions;
    return typeof actions === "function" ? actions(props.table.selectedTop.map((node) => node.row)) : actions;
  });
  const noun = () => (shown() === 1 ? "row" : "rows");
  /** 按从右起的位数认节点:数量变化时只有变了的位换内容。 */
  const places = createMemo(() => {
    const length = String(shown()).length;
    return Array.from({ length }, (_, index) => length - index);
  });

  function setMenuOpen(next: boolean): void {
    setMenu(next);
    if (next || !byPointer) return;
    byPointer = false;
    // 鼠标打开的:焦点回表格当前的行,不回 Actions 按钮。
    requestAnimationFrame(() =>
      requestAnimationFrame(() => props.table.wiring.element?.querySelector<HTMLElement>('tbody tr[tabindex="0"]')?.focus()),
    );
  }

  return (
    <Show when={count() > 0 || presence.mounted()}>
      <Portal>
        <div class="zx-data-table-selection" data-zx-size={props.size} ref={bar.ref}>
          <Show when={presence.mounted()}>
            <div
              data-part="bar"
              role="toolbar"
              aria-label="Selected rows"
              ref={presence.ref}
              on:keydown={(event: KeyboardEvent) => {
                if (event.key !== "Escape" || menu()) return;
                event.preventDefault();
                event.stopPropagation();
                props.table.clearSelection();
              }}
            >
              <span data-part="count" aria-hidden="true">
                <For each={places()}>
                  {(place) => <span data-part="digit">{String(shown()).at(-place)}</span>}
                </For>{" "}
                selected
              </span>
              <span data-part="sr" aria-live="polite">
                {shown()} selected
              </span>
              <Show when={items()}>
                <Button
                  variant="ghost"
                  shortcut={caps()}
                  onClick={(event: MouseEvent) => {
                    byPointer = event.detail > 0;
                    setMenu(true);
                  }}
                >
                  Actions
                </Button>
              </Show>
              <Tooltip content="Clear selection" shortcut="escape">
                <Button variant="ghost" size="icon" aria-label="Clear selection" onClick={() => props.table.clearSelection()}>
                  <Icon glyph={close} />
                </Button>
              </Tooltip>
            </div>
          </Show>
        </div>
        <Show when={items()}>
          {(list) => (
            <CommandMenuDialog
              open={menu()}
              onOpenChange={setMenuOpen}
              shortcut={count() > 0 ? shortcut() : null}
              title="Selection actions"
              description={`Actions for the ${shown()} selected ${noun()}.`}
            >
              <CommandMenu items={list()}>
                <CommandMenuInput placeholder={props.placeholder ?? `Act on ${shown()} ${noun()}…`} />
                <CommandMenuList
                  renderItem={(item) => (
                    <CommandMenuItem
                      value={item.value}
                      label={item.label}
                      icon={item.icon}
                      destructive={item.destructive}
                      disabled={item.disabled}
                      onSelect={item.onSelect}
                    />
                  )}
                />
                <CommandMenuEmpty>No action matches.</CommandMenuEmpty>
                <CommandMenuFooter />
              </CommandMenu>
            </CommandMenuDialog>
          )}
        </Show>
      </Portal>
    </Show>
  );
}

/* ── 保存的视图 ── */

export interface DataTableViewsProps {
  views: DataTableViewsState;
  firstLabel?: string;
  onDelete?: (view: DataTableView, restore: () => void) => void;
  size?: "default" | "compact";
}

const ALL = "__all";
/** 拖动或 `Alt + 方向键` 换序后标签滑到新位置。 */
const TAB_LAYOUT = { items: '[role="tab"]', tier: "moderate" } as const;

export function DataTableViews(props: DataTableViewsProps): JSX.Element {
  const [local] = splitProps(props, ["views", "firstLabel", "onDelete", "size"]);
  const [renaming, setRenaming] = createSignal<{ id: string; draft: string } | null>(null);
  let container: HTMLDivElement | undefined;
  let wasOpen = false;
  const known = new Set(untrack(() => local.views.views).map((view) => view.id));
  const reorder = createBehavior(reorderBehavior, () => ({
    items: "[data-reorder-id]",
    axis: "x" as const,
    line: () => container?.querySelector<HTMLElement>(':scope > [data-part="drop-line"]') ?? null,
    scroller: () => container ?? null,
    keys: true,
    onMove: local.views.move,
  }));
  const rename = createBehavior(viewRenameBehavior, () => ({ id: renaming()?.id ?? null }));
  const tabs = createBehavior(layout.behavior, () => TAB_LAYOUT);
  // 删掉最后一个视图后内容留到高度收完。
  const saved = createMemo(() => local.views.views.length > 0);
  const content = createHeld(saved);
  const collapsing = createBehavior(collapse.behavior, () => ({
    open: saved(),
    tier: "moderate" as const,
    onCloseComplete: content.release,
  }));

  // 刚存下的视图立即进入命名。
  createEffect(() => {
    const list = local.views.views;
    const value = local.views.value;
    const view = list.find((each) => each.id === value);
    if (view && !known.has(view.id)) setRenaming({ id: view.id, draft: view.name });
    for (const each of list) known.add(each.id);
  });

  function commit(): void {
    const current = renaming();
    if (!current) return;
    const name = current.draft.trim();
    batch(() => {
      if (name) local.views.rename(current.id, name);
      setRenaming(null);
    });
  }
  function remove(view: DataTableView): void {
    batch(() => {
      setRenaming(null);
      const restore = local.views.remove(view.id);
      local.onDelete?.(view, restore);
    });
  }
  const editing = createMemo(() => {
    const current = renaming();
    return current ? local.views.views.find((view) => view.id === current.id) : undefined;
  });
  const ids = keepFocus(createMemo(() => local.views.views.map((view) => view.id)));

  return (
    <div class="zx-data-table-views-collapse" data-part="collapse" ref={collapsing.ref}>
      <div data-part="collapse-content">
        <Show when={content.mounted()}>
          <div
            class="zx-data-table-views"
            data-zx-size={local.size}
            style={gutterStyle(local.views.gutter)}
            ref={mergeRefs((node: HTMLDivElement) => {
              container = node;
              reorder.ref(node);
            }, rename.ref)}
          >
            <Tabs
              value={local.views.value ?? ALL}
              onValueChange={(next) => local.views.open(next === ALL ? null : next)}
              size={local.size}
            >
              <TabsList ariaLabel="Saved views" ref={tabs.ref}>
                <TabsItem value={ALL} label={local.firstLabel ?? "All"} />
                <For each={ids()}>
                  {(id) => {
                    const view = createMemo<DataTableView>(
                      (previous) => local.views.views.find((each) => each.id === id) ?? previous,
                      untrack(() => local.views.views.find((each) => each.id === id)) as DataTableView,
                    );
                    const active = () => renaming()?.id === id;
                    return (
                      <TabsItem
                        value={id}
                        // 改名时标签文字就是草稿,随输入变宽。
                        label={active() ? renaming()?.draft || " " : view().name}
                        data-reorder-id={id}
                        data-renaming={active() ? "" : undefined}
                        onPointerDown={() => (wasOpen = local.views.value === id)}
                        onClick={() => {
                          if (wasOpen) setRenaming({ id, draft: view().name });
                          wasOpen = false;
                        }}
                      />
                    );
                  }}
                </For>
              </TabsList>
            </Tabs>
            <Show when={editing()}>
              {(view) => (
                <>
                  <input
                    data-part="rename"
                    ref={(node) => onMount(() => node.focus())}
                    aria-label="View name"
                    value={renaming()?.draft ?? ""}
                    onFocus={(event) => event.currentTarget.select()}
                    onInput={(event) => setRenaming({ id: view().id, draft: event.currentTarget.value })}
                    onBlur={(event) => {
                      if ((event.relatedTarget as HTMLElement | null)?.dataset.part !== "delete") commit();
                    }}
                    on:keydown={(event: KeyboardEvent) => {
                      if (event.key === "Enter") commit();
                      else if (event.key === "Escape") {
                        event.stopPropagation();
                        setRenaming(null);
                      } else return;
                      event.preventDefault();
                    }}
                  />
                  <Tooltip content="Delete view">
                    <button
                      type="button"
                      data-part="delete"
                      aria-label="Delete view"
                      onPointerDown={(event) => event.preventDefault()}
                      onClick={() => remove(view())}
                    >
                      <Icon glyph={close} />
                    </button>
                  </Tooltip>
                </>
              )}
            </Show>
            <div data-part="drop-line" aria-hidden="true" />
          </div>
        </Show>
      </div>
    </div>
  );
}
