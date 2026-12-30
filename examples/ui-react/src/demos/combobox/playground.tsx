import {
  Combobox,
  ComboboxChips,
  ComboboxContent,
  ComboboxEmpty,
  ComboboxInput,
  ComboboxList,
  type ComboboxVariant,
} from "@zerx-ui/react";
import { useState } from "react";

interface Props {
  multiple?: boolean;
  creatable?: boolean;
  hideSelected?: boolean;
  variant?: ComboboxVariant;
  icon?: boolean;
  clearable?: boolean;
  error?: boolean;
  disabled?: boolean;
}

const search = (
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeLinecap="round" strokeLinejoin="round">
    <path d="M10.5 4a6.5 6.5 0 1 1 0 13a6.5 6.5 0 1 1 0-13zM15.2 15.2L20 20" />
  </svg>
);

export default function Playground({
  multiple = true,
  creatable = false,
  hideSelected = false,
  variant = "bordered",
  icon = false,
  clearable = false,
  error = false,
  disabled = false,
}: Props) {
  const [items, setItems] = useState(["Design", "Engineering", "Marketing", "Sales", "Support"]);
  const create = (query: string) => {
    setItems([...items, query]);
    return { value: query, label: query };
  };
  const Field = multiple ? ComboboxChips : ComboboxInput;

  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 428 }}>
      {/* 单选与多选的值形状不同,切换时重建。 */}
      <Combobox
        key={String(multiple)}
        items={items}
        multiple={multiple}
        hideSelected={hideSelected}
        disabled={disabled}
        {...(creatable && { onCreate: create })}
      >
        <Field
          variant={variant}
          aria-label="Team"
          placeholder="Search teams…"
          icon={icon && search}
          clearable={clearable}
          error={error ? "Choose a team to continue." : undefined}
          style={{ width: 280 }}
        />
        <ComboboxContent>
          <ComboboxList />
          <ComboboxEmpty allSelected="Every team is added">No team found</ComboboxEmpty>
        </ComboboxContent>
      </Combobox>
    </div>
  );
}
