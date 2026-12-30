import { signal, View } from "nsh";
import {
  Combobox,
  ComboboxChips,
  ComboboxContent,
  ComboboxEmpty,
  ComboboxInput,
  ComboboxList,
  Icon,
} from "zerx-ui-nsh";

interface Props {
  multiple?: boolean;
  creatable?: boolean;
  hideSelected?: boolean;
  variant?: "bordered" | "borderless";
  icon?: boolean;
  clearable?: boolean;
  error?: boolean;
  disabled?: boolean;
}

const search = "M10.5 4a6.5 6.5 0 1 1 0 13a6.5 6.5 0 1 1 0-13zM15.2 15.2L20 20";

export default function Playground(props: Props) {
  const items = signal(["Design", "Engineering", "Marketing", "Sales", "Support"]);
  const create = (query: string) => {
    items.update((list) => [...list, query]);
    return { value: query, label: query };
  };
  // 单选与多选的值形状不同,切换时重建。
  const combobox = (many: boolean) => {
    const Field = many ? ComboboxChips : ComboboxInput;
    return (
      <Combobox
        items={items()}
        multiple={many}
        hideSelected={props.hideSelected ?? false}
        disabled={props.disabled ?? false}
        onCreate={props.creatable ? create : undefined}
      >
        <Field
          variant={props.variant ?? "bordered"}
          ariaLabel="Team"
          placeholder="Search teams…"
          icon={props.icon ? <Icon d={search} /> : undefined}
          clearable={props.clearable ?? false}
          error={props.error ? "Choose a team to continue." : ""}
          style={{ width: 280 }}
        />
        <ComboboxContent>
          <ComboboxList />
          <ComboboxEmpty allSelected="Every team is added">No team found</ComboboxEmpty>
        </ComboboxContent>
      </Combobox>
    );
  };

  return <View class="h-[428px] flex-row items-start justify-center">{combobox(props.multiple ?? true)}</View>;
}
