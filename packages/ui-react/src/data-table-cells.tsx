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
import { useState, type ReactNode } from "react";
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

export function BadgeFor({ option, value }: { option: DataTableOption | undefined; value: string }): ReactNode {
  return option?.color ? (
    <Badge variant="ghost" color={option.color as BadgeProps["color"]}>
      {option.label}
    </Badge>
  ) : (
    (option?.label ?? value)
  );
}

export function formatDateValue(value: unknown): string {
  const key = dateKey(value);
  return key ? dateFormatter("en-US", { month: "short", day: "numeric", year: "numeric" }).format(toUTCDate(key)) : "";
}

export function linkHref(column: { href?: string }, value: string): string {
  if (column.href) return column.href.replace("{value}", encodeURIComponent(value));
  return /^[a-z][a-z0-9+.-]*:/i.test(value) ? value : `https://${value}`;
}

function Tags({ values, options, lines }: { values: unknown[]; options: DataTableOption[]; lines: DataTableLines | undefined }): ReactNode {
  return (
    <span data-part="tags" data-lines={lines}>
      {values.map((value, index) => {
        const option = options.find((each) => each.value === String(value));
        return (
          <Badge key={index} color={(option?.color ?? "gray") as BadgeProps["color"]}>
            {option?.label ?? String(value)}
          </Badge>
        );
      })}
    </span>
  );
}

/** 静止时的内容。 */
export function CellDisplay<Row>({
  column,
  row,
  lines,
}: {
  column: DataTableColumn<Row>;
  row: Row;
  lines: DataTableLines | undefined;
}): ReactNode {
  const value = columnValue(column, row);
  if (column.cell) return column.cell(row, value);
  if (column.type === "tags") {
    return Array.isArray(value) ? <Tags values={value} options={columnOptions(column)} lines={lines} /> : null;
  }
  if (isEmptyValue(value)) return null;
  if (column.type === "select") {
    const text = String(value);
    return <BadgeFor option={columnOptions(column).find((each) => each.value === text)} value={text} />;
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
}

interface EditorProps<Row> {
  column: DataTableColumn<Row>;
  row: Row;
  lines: DataTableLines | undefined;
  onChange: (value: unknown) => void;
}

function TextEditor<Row>({ column, row, lines, onChange }: EditorProps<Row>): ReactNode {
  const value = valueText(columnValue(column, row));
  const link = column.type === "link";
  const [editing, setEditing] = useState(false);
  const single = lines === undefined || lines === 1;
  /**
   * 链接与单行文本静止时显示内容本身(放不下有省略号);文本域一直在(换节点会丢焦点)。
   * 静止的链接只占链接一个 tab stop。
   */
  const resting = !editing && value !== "" && (link || single);
  return (
    <div data-part="editor" data-kind={link ? "link" : "text"} data-lines={lines}>
      {resting && (
        <div data-part="cell-content">
          <CellDisplay column={column} row={row} lines={lines} />
        </div>
      )}
      <textarea
        rows={single ? 1 : 2}
        value={value}
        placeholder={column.placeholder}
        aria-label={columnLabel(column)}
        spellCheck={false}
        data-resting={resting ? "" : undefined}
        tabIndex={resting && link ? -1 : undefined}
        onFocus={(event) => {
          setEditing(true);
          // 从静止态进来时光标放到末尾。
          if (resting) event.target.setSelectionRange(value.length, value.length);
        }}
        onBlur={() => {
          setEditing(false);
          // 没带协议的链接补 https://。
          if (link && value && !/^[a-z][a-z0-9+.-]*:/i.test(value)) onChange(`https://${value}`);
        }}
        onChange={(event) => onChange(single ? event.target.value.replaceAll("\n", " ") : event.target.value)}
      />
    </div>
  );
}

function NumberEditor<Row>({ column, row, onChange }: EditorProps<Row>): ReactNode {
  const raw = columnValue(column, row);
  const value = isEmptyValue(raw) ? "" : String(raw);
  const choices = new Set((column.options ? columnOptions(column) : []).map((option) => Number(option.value)));
  if (value) choices.add(Number(value));
  const items = [...choices].sort((a, b) => a - b).map((number) => ({ value: String(number), label: String(number) }));
  const parse = (query: string) => Number(query.trim().replace(",", "."));
  return (
    <div data-part="editor" data-kind="number">
      <Combobox
        items={items}
        value={value}
        onValueChange={(next) => onChange(next === "" ? null : parse(String(next)))}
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
          placeholder={column.placeholder ?? "Empty"}
          aria-label={columnLabel(column)}
        />
        <ComboboxContent>
          <ComboboxEmpty>Type a number</ComboboxEmpty>
          <ComboboxList
            renderItem={(item) => (
              <ComboboxItem key={item.value} value={item.value}>
                {item.label}
              </ComboboxItem>
            )}
          />
        </ComboboxContent>
      </Combobox>
    </div>
  );
}

function TagsEditor<Row>({ column, row, lines, onChange }: EditorProps<Row>): ReactNode {
  const raw = columnValue(column, row);
  const value = Array.isArray(raw) ? raw.map(String) : [];
  const [created, setCreated] = useState<string[]>([]);
  const items = columnOptions(column).map((option) => ({ value: option.value, label: option.label, color: option.color ?? "gray" }));
  for (const extra of [...value, ...created]) {
    if (!items.some((item) => item.value === extra)) items.push({ value: extra, label: extra, color: "gray" });
  }
  return (
    <div data-part="editor" data-kind="tags" data-lines={lines}>
      <Combobox
        multiple
        items={items}
        value={value}
        onValueChange={(next) => onChange(next)}
        onCreate={
          column.creatable
            ? (query) => {
                setCreated((previous) => [...previous, query]);
                return { value: query, label: query, color: "gray" };
              }
            : undefined
        }
      >
        <ComboboxChips variant="borderless" placeholder={column.placeholder ?? ""} aria-label={columnLabel(column)} />
        <ComboboxContent>
          <ComboboxEmpty>No tags match</ComboboxEmpty>
          <ComboboxList
            renderItem={(item) => (
              <ComboboxItem key={item.value} value={item.value}>
                {item.label}
              </ComboboxItem>
            )}
          />
        </ComboboxContent>
      </Combobox>
    </div>
  );
}

function SelectEditor<Row>({ column, row, lines, onChange }: EditorProps<Row>): ReactNode {
  const value = valueText(columnValue(column, row));
  return (
    <div data-part="editor" data-kind="select">
      <DropdownMenu>
        <DropdownTrigger>
          <button type="button" data-part="select-trigger" aria-label={`${columnLabel(column)}: ${value || "empty"}`}>
            {value ? (
              <CellDisplay column={column} row={row} lines={lines} />
            ) : (
              <span data-part="placeholder">{column.placeholder ?? "Select"}</span>
            )}
          </button>
        </DropdownTrigger>
        <DropdownContent width={224} align="start">
          {columnOptions(column).map((option) => (
            <MenuItem
              key={option.value}
              value={option.value}
              label={option.label}
              checked={option.value === value}
              leading={
                option.color ? (
                  <span className="zx-data-table-dot" style={{ background: badgeDot(option.color) }} />
                ) : undefined
              }
              onSelect={() => onChange(option.value)}
            />
          ))}
        </DropdownContent>
      </DropdownMenu>
    </div>
  );
}

/** 圆点取 badge 的圆点色,没写颜色时用 gray。 */
export function badgeDot(color = "gray"): string {
  return `var(--zx-badge-${color}-dot, ${color})`;
}

export function CellEditor<Row>(props: EditorProps<Row>): ReactNode {
  const { column, row, onChange } = props;
  if (column.type === "number") return <NumberEditor {...props} />;
  if (column.type === "tags") return <TagsEditor {...props} />;
  if (column.type === "select") return <SelectEditor {...props} />;
  if (column.type === "date") {
    const value = columnValue(column, row);
    return (
      <div data-part="editor" data-kind="date">
        <DatePicker
          variant="ghost"
          ariaLabel={columnLabel(column)}
          placeholder={column.placeholder ?? "Pick a date"}
          value={dateKey(value)}
          onValueChange={(next) => onChange(writeDate(value, typeof next === "string" ? next : null))}
        />
      </div>
    );
  }
  return <TextEditor {...props} />;
}
