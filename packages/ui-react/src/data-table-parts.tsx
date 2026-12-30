/** DataTable 的可选部件:标题、搜索、筛选、列菜单、分页、选择栏、保存的视图。 */
import {
  columnLabel,
  dateFilterOps,
  filterOptions,
  pageSizeChoices,
  reorderBehavior,
  rowCountText,
  searchFieldBehavior,
  searchQuery,
  chipWidthBehavior,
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
import { chevronLeft, chevronRight, close, filter as filterGlyph, grip, plus, search as searchGlyph, sliders } from "@zerx-ui/core/glyphs";
import { kbdGroupCaps } from "@zerx-ui/core/kbd";
import * as collapse from "@zerx-ui/core/primitives/collapse";
import * as layout from "@zerx-ui/core/primitives/layout";
import { spring } from "@zerx-ui/core/tokens";
import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type CSSProperties,
  type ReactNode,
} from "react";
import { Portal, useBehavior, useMergedRefs, usePresence } from "./adapter.ts";
import { useExiting } from "./list.ts";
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
import { useShortcutMac } from "./kbd.tsx";
import { Select, SelectContent, SelectItem, SelectTrigger } from "./select.tsx";
import { Tabs, TabsItem, TabsList } from "./tabs.tsx";
import { Tooltip, TooltipGroup } from "./tooltip.tsx";

const gutterStyle = (gutter: number) => ({ "--zx-dt-gutter": `${gutter}px` }) as CSSProperties;

/* ── 标题 ── */

export interface DataTableTitleProps<Row> {
  table: DataTableState<Row>;
  as?: "h1" | "h2" | "h3";
  size?: "default" | "compact";
  children?: ReactNode;
}

export function DataTableTitle<Row>({ table, as: Tag = "h1", size, children }: DataTableTitleProps<Row>): ReactNode {
  return (
    <Tag className="zx-data-table-title" data-zx-size={size} style={gutterStyle(dataTableGutter(table))}>
      {children}
    </Tag>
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

export function DataTableSearch<Row>({
  table,
  column,
  placeholder = "Search…",
  collapsible = true,
  width = 224,
  size,
}: DataTableSearchProps<Row>): ReactNode {
  const query = searchQuery(table.search);
  const label = placeholder.replace(/…$/, "");
  const [expanded, setExpanded] = useState(query !== "");
  const open = !collapsible || expanded || query !== "";
  const input = useRef<HTMLInputElement>(null);
  const button = useRef<HTMLButtonElement>(null);
  const write = (next: string) => table.setSearch(column === undefined ? next : { column, query: next });
  const [fieldRef] = useBehavior(searchFieldBehavior, {
    open,
    width,
    onDismiss: () => {
      write("");
      setExpanded(false);
      if (collapsible) requestAnimationFrame(() => button.current?.focus());
    },
    firstRow: () => table.wiring.element?.querySelector<HTMLElement>("tbody tr[data-row-id][tabindex]"),
  });

  return (
    <div className="zx-data-table-search" data-zx-size={size}>
      <div data-part="field" ref={fieldRef}>
        <Icon glyph={searchGlyph} />
        <input
          ref={input}
          type="search"
          aria-label={label}
          placeholder={placeholder}
          value={query}
          tabIndex={open ? undefined : -1}
          onChange={(event) => write(event.target.value)}
          onBlur={() => {
            if (query === "") setExpanded(false);
          }}
        />
        {!open && (
          <Tooltip content={label}>
            <button
              ref={button}
              type="button"
              aria-label={label}
              onClick={() => {
                setExpanded(true);
                input.current?.focus();
              }}
            />
          </Tooltip>
        )}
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
function ColumnPicker<Row>({ table, align }: { table: DataTableState<Row>; align: "start" | "end" }): ReactNode {
  const [query, setQuery] = useState("");
  const columns = addable(table).filter((column) => columnLabel(column).toLowerCase().includes(query.trim().toLowerCase()));
  return (
    <DropdownContent width={224} align={align}>
      <DropdownSearch placeholder="Filter by…" value={query} onValueChange={setQuery} />
      {columns.map((column) => (
        <MenuItem
          key={column.id}
          value={column.id}
          label={columnLabel(column)}
          icon={column.icon}
          onSelect={() => {
            table.addFilter(column.id);
            table.setPageIndex(0);
          }}
        />
      ))}
      {columns.length === 0 && <DropdownEmpty>No columns match</DropdownEmpty>}
    </DropdownContent>
  );
}

export interface DataTablePartProps<Row> {
  table: DataTableState<Row>;
  size?: "default" | "compact";
}

export function DataTableFilters<Row>({ table, size }: DataTablePartProps<Row>): ReactNode {
  const count = table.columnFilters.length;
  const toggling = count > 0 && table.wiring.chipRows > 0;
  const [open, setOpen] = useState(false);

  if (toggling) {
    const hidden = table.filtersHidden;
    return (
      <Tooltip content={hidden ? `Show ${count} ${count === 1 ? "filter" : "filters"}` : "Hide filters"}>
        <Button
          className="zx-data-table-filter-button"
          data-zx-size={size}
          variant="ghost"
          size="icon"
          active={!hidden}
          aria-label="Filters"
          aria-pressed={!hidden}
          onClick={() => table.setFiltersHidden(!hidden)}
        >
          <Icon glyph={filterGlyph} />
          {hidden && <span data-part="dot" />}
        </Button>
      </Tooltip>
    );
  }
  return (
    <DropdownMenu open={open} onOpenChange={setOpen} size={size}>
      <Tooltip content="Filter" open={open ? false : undefined}>
        <DropdownTrigger>
          <Button data-zx-size={size} variant="ghost" size="icon" aria-label="Filter" disabled={addable(table).length === 0}>
            <Icon glyph={filterGlyph} />
          </Button>
        </DropdownTrigger>
      </Tooltip>
      <ColumnPicker table={table} align="end" />
    </DropdownMenu>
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

function Operator({ value, choices, onChange }: { value: string; choices: readonly string[]; onChange: (op: string) => void }): ReactNode {
  return (
    <DropdownMenu>
      <DropdownTrigger>
        <button type="button" data-part="word">
          {value}
        </button>
      </DropdownTrigger>
      <DropdownContent width={144} align="start">
        {choices.map((choice) => (
          <MenuItem key={choice} value={choice} label={capital(choice)} checked={choice === value} onSelect={() => onChange(choice)} />
        ))}
      </DropdownContent>
    </DropdownMenu>
  );
}

const CHIP_LIST = { tier: "moderate" } as const;
/** chip 进场起点与退场终点。 */
const CHIP_HIDDEN = { opacity: 0, blur: 4, scale: 0.96 };
const filterKey = (filter: DataTableFilter) => filter.id;

function Chip<Row>({
  table,
  filter,
  exiting,
  arriving,
  onExited,
}: {
  table: DataTableState<Row>;
  filter: DataTableFilter;
  /** 随整行一起到来时的序号(进场错开),否则 `undefined`。 */
  arriving: number | undefined;
  exiting: boolean;
  onExited: (key: string) => void;
}): ReactNode {
  const [ref] = useBehavior(layout.itemBehavior, {
    hidden: CHIP_HIDDEN,
    tier: "moderate",
    // 随整行到来的 chip 由样式按序号错开进场。
    ...(arriving !== undefined && { appear: false }),
    exiting,
    onExitComplete: () => onExited(filter.id),
  });
  const column = table.columns.find((each) => each.id === filter.id);
  const requested = table.wiring.requestedFilter === filter.id;
  const input = useRef<HTMLInputElement>(null);
  const [menuOpen, setMenuOpen] = useState(false);
  const { value } = filter;

  const [widthRef] = useBehavior(chipWidthBehavior, undefined);
  const chip = useRef<HTMLDivElement>(null);
  const chipRef = useMergedRefs<HTMLDivElement>(chip, ref, widthRef);

  // 一次请求只打开一次:文本和数字直接聚焦,选项菜单等 chip 落定后打开,日期不自动弹。
  useEffect(() => {
    if (!requested) return;
    const timer = window.setTimeout(
      () => {
        if (value.kind === "options") setMenuOpen(true);
        else input.current?.focus();
        table.wiring.requestFilter(null);
      },
      // 错开进场的 chip 再加上它自己的延迟。
      value.kind === "options" ? 150 + (parseFloat(getComputedStyle(chip.current as HTMLElement).animationDelay) || 0) * 1000 : 0,
    );
    return () => window.clearTimeout(timer);
  }, [requested]);

  if (!column) return null;
  const label = columnLabel(column);
  const update = (next: DataTableFilterValue) => table.setFilter(filter.id, next);
  let body: ReactNode;

  if (value.kind === "text") {
    const op = value.op ?? "contains";
    const needsQuery = op !== "is empty" && op !== "is not empty";
    body = (
      <>
        <Operator value={op} choices={textFilterOps} onChange={(next) => update({ ...value, op: next as TextFilterOp })} />
        {needsQuery && (
          <input
            ref={input}
            data-part="input"
            aria-label={`${label} filter text`}
            placeholder="text"
            value={value.query}
            onChange={(event) => update({ ...value, query: event.target.value })}
          />
        )}
      </>
    );
  } else if (value.kind === "number") {
    const bound = (key: "min" | "max") => (
      <NumberBound
        ref={key === "min" ? input : undefined}
        name={`${label} ${key}`}
        placeholder={key}
        value={value[key]}
        onChange={(next) => update({ ...value, [key]: next })}
      />
    );
    body = (
      <>
        <span data-part="word">from</span>
        {bound("min")}
        <span data-part="word">to</span>
        {bound("max")}
      </>
    );
  } else if (value.kind === "date") {
    const op = value.op ?? "between";
    const range = op === "between";
    body = (
      <>
        <Operator value={op} choices={dateFilterOps} onChange={(next) => update({ ...value, op: next as DateFilterOp })} />
        <DatePicker
          variant="ghost"
          typeable
          fitLabel
          mode={range ? "range" : "single"}
          presets={range ? datePresets() : undefined}
          placeholder="any day"
          ariaLabel={`${label} filter date`}
          value={range ? (value.from ? { from: value.from, to: value.to } : null) : (value.from ?? null)}
          onValueChange={(next) => {
            if (next === null || typeof next === "string") update({ ...value, from: next ?? undefined, to: undefined });
            else update({ ...value, from: next.from, to: next.to });
          }}
        />
      </>
    );
  } else {
    const options = filterOptions(column, table.data);
    const picked = options.filter((option) => value.values.includes(option.value));
    const many = picked.length > 1;
    const word = value.op === "is not" ? (many ? "is none of" : "is not") : many ? "is any of" : "is";
    body = (
      <>
        <DropdownMenu>
          <DropdownTrigger>
            <button type="button" data-part="word">
              {word}
            </button>
          </DropdownTrigger>
          <DropdownContent width={144} align="start">
            {(["is", "is not"] as const).map((choice) => (
              <MenuItem
                key={choice}
                value={choice}
                label={capital(choice)}
                checked={choice === (value.op ?? "is")}
                onSelect={() => update({ ...value, op: choice })}
              />
            ))}
          </DropdownContent>
        </DropdownMenu>
        <DropdownMenu open={menuOpen} onOpenChange={setMenuOpen}>
          <DropdownTrigger>
            <button type="button" data-part="value" data-empty={picked.length ? undefined : ""}>
              {picked.length === 0 ? (
                "any"
              ) : (
                <>
                  <span aria-hidden="true">
                    {picked
                      .filter((option) => option.color)
                      .slice(0, 4)
                      .map((option) => (
                        <span key={option.value} className="zx-data-table-dot" style={{ background: badgeDot(option.color) }} />
                      ))}
                  </span>
                  {many ? `${picked.length} items` : picked[0]?.label}
                </>
              )}
            </button>
          </DropdownTrigger>
          <DropdownContent width={192} multiple>
            {options.map((option) => {
              const checked = value.values.includes(option.value);
              return (
                <MenuItem
                  key={option.value}
                  value={option.value}
                  label={option.label}
                  checked={checked}
                  closeOnClick={false}
                  leading={
                    option.color ? (
                      <span className="zx-data-table-dot" style={{ background: badgeDot(option.color) }} />
                    ) : undefined
                  }
                  onSelect={() =>
                    update({
                      ...value,
                      values: checked ? value.values.filter((each) => each !== option.value) : [...value.values, option.value],
                    })
                  }
                />
              );
            })}
          </DropdownContent>
        </DropdownMenu>
      </>
    );
  }

  return (
    <div
      ref={chipRef}
      className="zx-data-table-chip"
      role="group"
      aria-label={`${label} filter`}
      data-exiting={exiting ? "" : undefined}
      data-arriving={arriving === undefined ? undefined : ""}
      style={arriving === undefined ? undefined : ({ "--zx-dt-chip-index": arriving } as CSSProperties)}
    >
      <span data-part="content">
        <span data-part="name">{label}</span>
        {body}
        <Tooltip content="Remove filter">
          <button type="button" data-part="remove" aria-label={`Remove the ${label} filter`} onClick={() => table.setFilter(filter.id, null)}>
            <Icon glyph={close} />
          </button>
        </Tooltip>
      </span>
    </div>
  );
}

/** 数字边界:保留键入中的文本(`-`、`1.`),解析出数字才写回。 */
function NumberBound({
  ref,
  name,
  placeholder,
  value,
  onChange,
}: {
  ref: React.Ref<HTMLInputElement> | undefined;
  name: string;
  placeholder: string;
  value: number | undefined;
  onChange: (value: number | undefined) => void;
}): ReactNode {
  const parse = (text: string) => {
    const number = Number(text.replace(",", "."));
    return text.trim() === "" || Number.isNaN(number) ? undefined : number;
  };
  const [text, setText] = useState(value === undefined ? "" : String(value));
  if (parse(text) !== value) setText(value === undefined ? "" : String(value));
  return (
    <input
      ref={ref}
      data-part="input"
      inputMode="decimal"
      aria-label={name}
      placeholder={placeholder}
      value={text}
      onChange={(event) => {
        setText(event.target.value);
        onChange(parse(event.target.value));
      }}
    />
  );
}

export interface DataTableFilterChipsProps<Row> extends DataTablePartProps<Row> {
  actions?: ReactNode;
}

export function DataTableFilterChips<Row>({ table, actions, size }: DataTableFilterChipsProps<Row>): ReactNode {
  useLayoutEffect(() => {
    const register = table.wiring.setChipRows;
    register(1);
    return () => register(-1);
  }, []);
  const open = table.columnFilters.length > 0 && !table.filtersHidden;
  // 退场时内容保持最后的样子。
  const [last, setLast] = useState(table.columnFilters);
  if (open && last !== table.columnFilters) setLast(table.columnFilters);
  const filters = open ? table.columnFilters : last;
  const [entries, remove] = useExiting(filters, filterKey);
  // 整行收起分两步:各项先淡出(exit-fast),之后高度再收。
  const [lingering, setLingering] = useState(open);
  if (open && !lingering) setLingering(true);
  useEffect(() => {
    if (open) return;
    const timer = window.setTimeout(() => setLingering(false), spring.fast.exit * 1000);
    return () => window.clearTimeout(timer);
  }, [open]);
  // 整行刚出现时在场的 chip 错开进场;首次渲染与加进已有行里的不错开。
  const [wasOpen, setWasOpen] = useState(open);
  const [arriving, setArriving] = useState<readonly string[]>([]);
  if (open !== wasOpen) {
    setWasOpen(open);
    setArriving(open ? filters.map(filterKey) : []);
  }
  const arrivalOf = (key: string) => (arriving.includes(key) ? arriving.indexOf(key) : undefined);
  const [ref] = useBehavior(collapse.behavior, { open: open || lingering, tier: "moderate" });
  const [listRef] = useBehavior(layout.behavior, CHIP_LIST);
  const [adding, setAdding] = useState(false);

  return (
    <div className="zx-data-table-chips" data-zx-size={size} data-part="collapse" data-closing={!open && lingering ? "" : undefined} ref={ref} style={gutterStyle(dataTableGutter(table))}>
      <div data-part="collapse-content">
        <div data-part="list" className="zx-reveal-product-subtle" data-zx-layout="" ref={listRef}>
          {entries.map((entry) => (
            <Chip
              key={entry.key}
              table={table}
              filter={entry.item}
              exiting={entry.exiting}
              arriving={arrivalOf(entry.key)}
              onExited={remove}
            />
          ))}
          {addable(table).length > 0 && (
            <DropdownMenu open={adding} onOpenChange={setAdding}>
              <Tooltip content="Add filter" open={adding ? false : undefined}>
                <DropdownTrigger>
                  <Button
                    variant="ghost"
                    size="icon"
                    aria-label="Add filter"
                    data-arriving={arriving.length ? "" : undefined}
                    style={arriving.length ? ({ "--zx-dt-chip-index": arriving.length - 1 } as CSSProperties) : undefined}
                  >
                    <Icon glyph={plus} />
                  </Button>
                </DropdownTrigger>
              </Tooltip>
              <ColumnPicker table={table} align="start" />
            </DropdownMenu>
          )}
          {actions}
        </div>
      </div>
    </div>
  );
}

/* ── Columns 菜单 ── */

export interface DataTableViewOptionsProps<Row> extends DataTablePartProps<Row> {
  label?: string;
}

export function DataTableViewOptions<Row>({ table, label = "Columns", size }: DataTableViewOptionsProps<Row>): ReactNode {
  const [open, setOpen] = useState(false);
  const data = table.columns.filter((column) => !column.helper);
  const listed = data.filter((column) => column.hideable !== false);
  const wrappable = data.filter((column) => column.lines !== undefined);
  const wrapped = wrappable.length > 0 && wrappable.every((column) => table.linesOf(column) === "wrap");
  const [listRef] = useBehavior(reorderBehavior, {
    items: "[data-reorder-id]",
    axis: "y",
    handle: ".zx-data-table-grip",
    keys: true,
    onMove: table.moveColumn,
  });

  function wrap(next: boolean): void {
    const lines: Record<string, DataTableLines> = { ...table.columnLines };
    for (const column of wrappable) {
      lines[column.id] = next ? "wrap" : column.lines === "wrap" ? 1 : (column.lines as DataTableLines);
    }
    table.setColumnLines(lines);
  }

  return (
    <DropdownMenu open={open} onOpenChange={setOpen} size={size}>
      <Tooltip content={label} open={open ? false : undefined}>
        <DropdownTrigger>
          <Button data-zx-size={size} variant="ghost" size="icon" aria-label={label}>
            <Icon glyph={sliders} />
          </Button>
        </DropdownTrigger>
      </Tooltip>
      <DropdownContent align="end" width={224} multiple ref={listRef}>
        {wrappable.length > 0 && (
          <>
            <MenuItem value="__wrap" label="Wrap text" checked={wrapped} closeOnClick={false} onSelect={() => wrap(!wrapped)} />
            <DropdownSeparator />
          </>
        )}
        <DropdownLabel>{label}</DropdownLabel>
        {listed.map((column) => {
          const visible = table.columnVisibility[column.id] !== false;
          return (
            <MenuItem
              key={column.id}
              value={column.id}
              label={columnLabel(column)}
              icon={column.icon}
              checked={visible}
              closeOnClick={false}
              data-reorder-id={column.id}
              leading={
                <span className="zx-data-table-grip" aria-hidden="true">
                  <Icon glyph={grip} />
                </span>
              }
              onSelect={() => table.setColumnVisibility({ ...table.columnVisibility, [column.id]: !visible })}
            />
          );
        })}
      </DropdownContent>
    </DropdownMenu>
  );
}

/* ── 分页 ── */

export interface DataTablePaginationProps<Row> extends DataTablePartProps<Row> {
  pageSizes?: number[];
}

const defaultPageSizes = [10, 20, 50];

export function DataTablePagination<Row>({ table, pageSizes = defaultPageSizes, size }: DataTablePaginationProps<Row>): ReactNode {
  const { pageIndex, pageCount, pageSize } = table;
  const choices = pageSizeChoices(pageSizes, pageSize);
  return (
    <div className="zx-data-table-pagination" data-zx-size={size}>
      <div data-part="count" aria-live="polite">
        {rowCountText(table.selectedTop.length, table.pageNodes.length, table.total, pageCount)}
      </div>
      <div data-part="controls">
        {choices.length > 0 && (
          <div data-part="group">
            <span>Rows per page</span>
            <Select value={String(pageSize)} onValueChange={(next) => table.setPageSize(Number(next))} size={size}>
              <SelectTrigger variant="borderless" aria-label="Rows per page" />
              <SelectContent>
                {choices.map((choice) => (
                  <SelectItem key={choice} value={String(choice)} label={String(choice)} />
                ))}
              </SelectContent>
            </Select>
          </div>
        )}
        <div data-part="group">
          <span>
            Page {pageIndex + 1} of {pageCount}
          </span>
          <TooltipGroup>
            <Tooltip content="Previous page">
              <Button
                data-part="nav"
                variant="ghost"
                size="icon"
                aria-label="Previous page"
                disabled={pageIndex <= 0}
                onClick={() => table.setPageIndex(pageIndex - 1)}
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
                disabled={pageIndex >= pageCount - 1}
                onClick={() => table.setPageIndex(pageIndex + 1)}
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

export interface DataTableSelectionBarProps<Row> extends DataTablePartProps<Row> {
  actions?: CommandMenuItemData[] | ((rows: Row[]) => CommandMenuItemData[]);
  shortcut?: string | null;
  placeholder?: string;
}

export function DataTableSelectionBar<Row>({
  table,
  actions,
  shortcut = "mod+k",
  placeholder,
  size,
}: DataTableSelectionBarProps<Row>): ReactNode {
  const selected = table.selectedTop;
  const count = selected.length;
  // 退场期间保留最后的数字。
  const [shown, setShown] = useState(count);
  if (count > 0 && count !== shown) setShown(count);
  const [inView, setInView] = useState(false);
  const [menu, setMenu] = useState(false);
  const byPointer = useRef(false);
  const mac = useShortcutMac();
  const open = count > 0 && inView;
  const presence = usePresence({ open, kind: "popup", tier: "moderate", side: "top", distance: 8 });
  const [barRef] = useBehavior(
    selectionBarBehavior,
    { anchor: () => table.wiring.element, onVisibleChange: setInView, count: shown },
    count > 0 || presence.mounted,
  );
  const ref = useMergedRefs<HTMLDivElement>(barRef);
  if (count === 0 && !presence.mounted) return null;

  const items = typeof actions === "function" ? actions(selected.map((node) => node.row)) : actions;
  const noun = shown === 1 ? "row" : "rows";

  function setMenuOpen(next: boolean): void {
    setMenu(next);
    if (next || !byPointer.current) return;
    byPointer.current = false;
    // 鼠标打开的:焦点回表格当前的行,不回 Actions 按钮。
    requestAnimationFrame(() =>
      requestAnimationFrame(() => table.wiring.element?.querySelector<HTMLElement>('tbody tr[tabindex="0"]')?.focus()),
    );
  }

  return (
    <Portal>
      <div className="zx-data-table-selection" data-zx-size={size} ref={ref}>
        {presence.mounted && (
          <div
            data-part="bar"
            role="toolbar"
            aria-label="Selected rows"
            ref={presence.ref}
            onKeyDown={(event) => {
              if (event.key !== "Escape" || menu) return;
              event.preventDefault();
              event.stopPropagation();
              table.clearSelection();
            }}
          >
            <span data-part="count" aria-hidden="true">
              {[...String(shown)].map((digit, index, all) => (
                <span key={all.length - index} data-part="digit">
                  {digit}
                </span>
              ))}{" "}
              selected
            </span>
            <span data-part="sr" aria-live="polite">
              {shown} selected
            </span>
            {items && (
              <Button
                variant="ghost"
                shortcut={shortcut ? kbdGroupCaps(shortcut, mac) : undefined}
                onClick={(event) => {
                  byPointer.current = event.detail > 0;
                  setMenu(true);
                }}
              >
                Actions
              </Button>
            )}
            <Tooltip content="Clear selection" shortcut="escape">
              <Button variant="ghost" size="icon" aria-label="Clear selection" onClick={table.clearSelection}>
                <Icon glyph={close} />
              </Button>
            </Tooltip>
          </div>
        )}
      </div>
      {items && (
        <CommandMenuDialog
          open={menu}
          onOpenChange={setMenuOpen}
          shortcut={count > 0 ? shortcut : null}
          title="Selection actions"
          description={`Actions for the ${shown} selected ${noun}.`}
        >
          <CommandMenu items={items}>
            <CommandMenuInput placeholder={placeholder ?? `Act on ${shown} ${noun}…`} />
            <CommandMenuList
              renderItem={(item: CommandMenuItemData) => (
                <CommandMenuItem
                  key={item.value}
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
    </Portal>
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

export function DataTableViews({ views: state, firstLabel = "All", onDelete, size }: DataTableViewsProps): ReactNode {
  const [renaming, setRenaming] = useState<{ id: string; draft: string } | null>(null);
  const container = useRef<HTMLDivElement>(null);
  const wasOpen = useRef(false);
  const known = useRef(new Set(state.views.map((view) => view.id)));
  const [reorderRef] = useBehavior(reorderBehavior, {
    items: "[data-reorder-id]",
    axis: "x",
    line: () => container.current?.querySelector<HTMLElement>(':scope > [data-part="drop-line"]') ?? null,
    scroller: () => container.current,
    keys: true,
    onMove: state.move,
  });
  const [renameRef] = useBehavior(viewRenameBehavior, { id: renaming?.id ?? null });
  const ref = useMergedRefs<HTMLDivElement>(container, reorderRef, renameRef);
  const [tabsRef] = useBehavior(layout.behavior, TAB_LAYOUT);
  // 删掉最后一个视图后内容留到高度收完。
  const saved = state.views.length > 0;
  const [lingering, setLingering] = useState(saved);
  if (saved && !lingering) setLingering(true);
  const [collapseRef] = useBehavior(collapse.behavior, {
    open: saved,
    tier: "moderate",
    onCloseComplete: () => setLingering(false),
  });

  // 刚存下的视图立即进入命名。
  useEffect(() => {
    const view = state.views.find((each) => each.id === state.value);
    if (view && !known.current.has(view.id)) setRenaming({ id: view.id, draft: view.name });
    for (const each of state.views) known.current.add(each.id);
  }, [state.views, state.value]);

  function commit(): void {
    if (!renaming) return;
    const name = renaming.draft.trim();
    if (name) state.rename(renaming.id, name);
    setRenaming(null);
  }
  function remove(view: DataTableView): void {
    setRenaming(null);
    const restore = state.remove(view.id);
    onDelete?.(view, restore);
  }
  const editing = renaming ? state.views.find((view) => view.id === renaming.id) : undefined;

  return (
    <div className="zx-data-table-views-collapse" data-part="collapse" ref={collapseRef}>
      <div data-part="collapse-content">
        {(saved || lingering) && (
          <div className="zx-data-table-views" data-zx-size={size} style={gutterStyle(state.gutter)} ref={ref}>
            <Tabs value={state.value ?? ALL} onValueChange={(next) => state.open(next === ALL ? null : next)} size={size}>
              <TabsList ariaLabel="Saved views" ref={tabsRef}>
                <TabsItem value={ALL} label={firstLabel} />
                {state.views.map((view) => {
                  const active = renaming?.id === view.id;
                  return (
                    <TabsItem
                      key={view.id}
                      value={view.id}
                      // 改名时标签文字就是草稿,随输入变宽。
                      label={active ? renaming.draft || " " : view.name}
                      data-reorder-id={view.id}
                      data-renaming={active ? "" : undefined}
                      onPointerDown={() => (wasOpen.current = state.value === view.id)}
                      onClick={() => {
                        if (wasOpen.current) setRenaming({ id: view.id, draft: view.name });
                        wasOpen.current = false;
                      }}
                    />
                  );
                })}
              </TabsList>
            </Tabs>
            {renaming && editing && (
              <>
                <input
                  data-part="rename"
                  autoFocus
                  aria-label="View name"
                  value={renaming.draft}
                  onFocus={(event) => event.target.select()}
                  onChange={(event) => setRenaming({ id: renaming.id, draft: event.target.value })}
                  onBlur={(event) => {
                    if ((event.relatedTarget as HTMLElement | null)?.dataset.part !== "delete") commit();
                  }}
                  onKeyDown={(event) => {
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
                    onClick={() => remove(editing)}
                  >
                    <Icon glyph={close} />
                  </button>
                </Tooltip>
              </>
            )}
            <div data-part="drop-line" aria-hidden="true" />
          </div>
        )}
      </div>
    </div>
  );
}
