/** DataTable 单元格的静止显示与各类型编辑器。 */
import {
  columnLabel,
  columnOptions,
  columnValue,
  dateKey,
  isEmptyValue,
  valueText,
  writeDate,
  type DataTableLines,
  type DataTableOption,
} from "@zerx-ui/core/data-table";
import { dateFormatter, toUTCDate } from "@zerx-ui/core/date";
import { createMemo, createSignal, For, Index, Show, type JSX } from "solid-js";
import { createTextValue } from "./adapter.ts";
import { Badge, type BadgeProps } from "./badge.tsx";
import {
  Combobox,
  ComboboxChips,
  ComboboxContent,
  ComboboxEmpty,
  ComboboxInput,
  ComboboxItem,
  ComboboxList,
} from "./combobox.tsx";
import type { DataTableColumn } from "./data-table-state.ts";
import { DatePicker } from "./date-picker.tsx";
import { DropdownContent, DropdownMenu, DropdownTrigger, MenuItem } from "./dropdown.tsx";

export function formatDateValue(value: unknown): string {
  const key = dateKey(value);
  return key ? dateFormatter("en-US", { month: "short", day: "numeric", year: "numeric" }).format(toUTCDate(key)) : "";
}

export function linkHref(column: { href?: string }, value: string): string {
  if (column.href) return column.href.replace("{value}", encodeURIComponent(value));
  return /^[a-z][a-z0-9+.-]*:/i.test(value) ? value : `https://${value}`;
}

function Tags(props: { values: unknown[]; options: DataTableOption[]; lines: DataTableLines | undefined }): JSX.Element {
  return (
    <span data-part="tags" data-lines={props.lines}>
      <Index each={props.values}>
        {(value) => {
          const option = () => props.options.find((each) => each.value === String(value()));
          return (
            <Badge color={(option()?.color ?? "gray") as BadgeProps["color"]}>
              {option()?.label ?? String(value())}
            </Badge>
          );
        }}
      </Index>
    </span>
  );
}

interface CellProps<Row> {
  column: DataTableColumn<Row>;
  row: Row;
  lines: DataTableLines | undefined;
}

/** 静止时的内容。 */
export function CellDisplay<Row>(props: CellProps<Row>): JSX.Element {
  // 值或行变了才重画:自定义 `cell` 返回的是新节点。
  return createMemo(() => {
    const column = props.column;
    const row = props.row;
    const value = columnValue(column, row);
    if (column.cell) return column.cell(row, value);
    if (column.type === "tags") {
      return Array.isArray(value) ? (
        <Tags values={value} options={columnOptions(column)} lines={props.lines} />
      ) : null;
    }
    if (isEmptyValue(value)) return null;
    if (column.type === "select") {
      const text = String(value);
      const option = columnOptions(column).find((each) => each.value === text);
      return option?.color ? (
        <Badge variant="ghost" color={option.color as BadgeProps["color"]}>
          {option.label}
        </Badge>
      ) : (
        (option?.label ?? text)
      );
    }
    if (column.type === "date" || value instanceof Date) return formatDateValue(value) || valueText(value);
    if (column.type === "link") {
      const text = String(value);
      const href = linkHref(column, text);
      const external = /^https?:/i.test(href);
      return (
        <a data-part="link" href={href} target={external ? "_blank" : undefined} rel={external ? "noreferrer" : undefined}>
          {text}
        </a>
      );
    }
    return valueText(value);
  }) as unknown as JSX.Element;
}

type EditorProps<Row> = CellProps<Row> & {
  onChange: (value: unknown) => void;
};

function TextEditor<Row>(props: EditorProps<Row>): JSX.Element {
  const value = createMemo(() => valueText(columnValue(props.column, props.row)));
  const link = () => props.column.type === "link";
  const [editing, setEditing] = createSignal(false);
  const single = () => props.lines === undefined || props.lines === 1;
  /**
   * 链接与单行文本静止时显示内容本身(放不下有省略号);文本域一直在(换节点会丢焦点)。
   * 静止的链接只占链接一个 tab stop。
   */
  const resting = createMemo(() => !editing() && value() !== "" && (link() || single()));
  const text = createTextValue(value, undefined, (next) => props.onChange(next));
  return (
    <div data-part="editor" data-kind={link() ? "link" : "text"} data-lines={props.lines}>
      <Show when={resting()}>
        <div data-part="cell-content">
          <CellDisplay column={props.column} row={props.row} lines={props.lines} />
        </div>
      </Show>
      <textarea
        rows={single() ? 1 : 2}
        placeholder={props.column.placeholder}
        aria-label={columnLabel(props.column)}
        spellcheck={false}
        data-resting={resting() ? "" : undefined}
        tabindex={resting() && link() ? -1 : undefined}
        ref={text.ref}
        onFocus={(event) => {
          // 从静止态进来时光标放到末尾。
          const wasResting = resting();
          setEditing(true);
          if (wasResting) event.currentTarget.setSelectionRange(value().length, value().length);
        }}
        onBlur={() => {
          setEditing(false);
          // 没带协议的链接补 https://。
          if (link() && value() && !/^[a-z][a-z0-9+.-]*:/i.test(value())) props.onChange(`https://${value()}`);
        }}
        onInput={(event) =>
          text.input(single() ? event.currentTarget.value.replaceAll("\n", " ") : event.currentTarget.value)
        }
      >
        {text.initial}
      </textarea>
    </div>
  );
}

function NumberEditor<Row>(props: EditorProps<Row>): JSX.Element {
  const value = createMemo(() => {
    const raw = columnValue(props.column, props.row);
    return isEmptyValue(raw) ? "" : String(raw);
  });
  const items = createMemo(() => {
    const choices = new Set((props.column.options ? columnOptions(props.column) : []).map((option) => Number(option.value)));
    if (value()) choices.add(Number(value()));
    return [...choices].sort((a, b) => a - b).map((number) => ({ value: String(number), label: String(number) }));
  });
  const parse = (query: string) => Number(query.trim().replace(",", "."));
  return (
    <div data-part="editor" data-kind="number">
      <Combobox
        items={items()}
        value={value()}
        onValueChange={(next) => props.onChange(next === "" ? null : parse(String(next)))}
        filter={(item, query) => item.label.startsWith(query.trim())}
        onCreate={(query) => {
          const number = parse(query);
          return query.trim() && Number.isFinite(number) ? { value: String(number), label: String(number) } : undefined;
        }}
        createLabel={(query) => `Use ${parse(query)}`}
      >
        <ComboboxInput
          variant="borderless"
          icon={null}
          placeholder={props.column.placeholder ?? "Empty"}
          aria-label={columnLabel(props.column)}
        />
        <ComboboxContent>
          <ComboboxEmpty>Type a number</ComboboxEmpty>
          <ComboboxList renderItem={(item) => <ComboboxItem value={item.value}>{item.label}</ComboboxItem>} />
        </ComboboxContent>
      </Combobox>
    </div>
  );
}

function TagsEditor<Row>(props: EditorProps<Row>): JSX.Element {
  const value = createMemo(() => {
    const raw = columnValue(props.column, props.row);
    return Array.isArray(raw) ? raw.map(String) : [];
  });
  const [created, setCreated] = createSignal<string[]>([]);
  const items = createMemo(() => {
    const list = columnOptions(props.column).map((option) => ({
      value: option.value,
      label: option.label,
      color: option.color ?? "gray",
    }));
    for (const extra of [...value(), ...created()]) {
      if (!list.some((item) => item.value === extra)) list.push({ value: extra, label: extra, color: "gray" });
    }
    return list;
  });
  return (
    <div data-part="editor" data-kind="tags" data-lines={props.lines}>
      <Combobox
        multiple
        items={items()}
        value={value()}
        onValueChange={(next) => props.onChange(next)}
        onCreate={
          props.column.creatable
            ? (query) => {
                setCreated((previous) => [...previous, query]);
                return { value: query, label: query, color: "gray" };
              }
            : undefined
        }
      >
        <ComboboxChips
          variant="borderless"
          placeholder={props.column.placeholder ?? ""}
          aria-label={columnLabel(props.column)}
        />
        <ComboboxContent>
          <ComboboxEmpty>No tags match</ComboboxEmpty>
          <ComboboxList renderItem={(item) => <ComboboxItem value={item.value}>{item.label}</ComboboxItem>} />
        </ComboboxContent>
      </Combobox>
    </div>
  );
}

function SelectEditor<Row>(props: EditorProps<Row>): JSX.Element {
  const value = createMemo(() => valueText(columnValue(props.column, props.row)));
  return (
    <div data-part="editor" data-kind="select">
      <DropdownMenu>
        <DropdownTrigger>
          <button
            type="button"
            data-part="select-trigger"
            aria-label={`${columnLabel(props.column)}: ${value() || "empty"}`}
          >
            <Show
              when={value()}
              fallback={<span data-part="placeholder">{props.column.placeholder ?? "Select"}</span>}
            >
              <CellDisplay column={props.column} row={props.row} lines={props.lines} />
            </Show>
          </button>
        </DropdownTrigger>
        <DropdownContent width={224} align="start">
          <For each={columnOptions(props.column)}>
            {(option) => (
              <MenuItem
                value={option.value}
                label={option.label}
                checked={option.value === value()}
                leading={
                  option.color ? (
                    <span class="zx-data-table-dot" style={{ background: badgeDot(option.color) }} />
                  ) : undefined
                }
                onSelect={() => props.onChange(option.value)}
              />
            )}
          </For>
        </DropdownContent>
      </DropdownMenu>
    </div>
  );
}

/** 圆点取 badge 的圆点色,没写颜色时用 gray。 */
export function badgeDot(color = "gray"): string {
  return `var(--zx-badge-${color}-dot, ${color})`;
}

/** 列类型在一个单元格的生命周期里不变。 */
export function CellEditor<Row>(props: EditorProps<Row>): JSX.Element {
  const type = props.column.type;
  if (type === "number") return <NumberEditor {...props} />;
  if (type === "tags") return <TagsEditor {...props} />;
  if (type === "select") return <SelectEditor {...props} />;
  if (type === "date") {
    const value = createMemo(() => columnValue(props.column, props.row));
    return (
      <div data-part="editor" data-kind="date">
        <DatePicker
          variant="ghost"
          ariaLabel={columnLabel(props.column)}
          placeholder={props.column.placeholder ?? "Pick a date"}
          value={dateKey(value())}
          onValueChange={(next) => props.onChange(writeDate(value(), typeof next === "string" ? next : null))}
        />
      </div>
    );
  }
  return <TextEditor {...props} />;
}
