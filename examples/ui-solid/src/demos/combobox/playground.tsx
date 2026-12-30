import {
  Combobox,
  ComboboxChips,
  ComboboxContent,
  ComboboxEmpty,
  ComboboxInput,
  ComboboxList,
  type ComboboxVariant,
} from "@zerx-ui/solid";
import { createSignal, Show } from "solid-js";
import { Dynamic } from "solid-js/web";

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

const search = () => (
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path d="M10.5 4a6.5 6.5 0 1 1 0 13a6.5 6.5 0 1 1 0-13zM15.2 15.2L20 20" />
  </svg>
);

export default function Playground(props: Props) {
  const [items, setItems] = createSignal(["Design", "Engineering", "Marketing", "Sales", "Support"]);
  const create = (query: string) => {
    setItems([...items(), query]);
    return { value: query, label: query };
  };
  const multiple = () => props.multiple ?? true;

  return (
    <div style={{ display: "flex", "justify-content": "center", "align-items": "flex-start", height: "428px" }}>
      {/* 单选与多选的值形状不同,切换时重建。 */}
      <Show when={String(multiple())} keyed>
        {(mode) => (
          <Combobox
            items={items()}
            multiple={mode === "true"}
            hideSelected={props.hideSelected ?? false}
            disabled={props.disabled ?? false}
            {...(props.creatable ? { onCreate: create } : {})}
          >
            <Dynamic
              component={mode === "true" ? ComboboxChips : ComboboxInput}
              variant={props.variant ?? "bordered"}
              aria-label="Team"
              placeholder="Search teams…"
              icon={props.icon && search()}
              clearable={props.clearable ?? false}
              error={props.error ? "Choose a team to continue." : undefined}
              style={{ width: "280px" }}
            />
            <ComboboxContent>
              <ComboboxList />
              <ComboboxEmpty allSelected="Every team is added">No team found</ComboboxEmpty>
            </ComboboxContent>
          </Combobox>
        )}
      </Show>
    </div>
  );
}
