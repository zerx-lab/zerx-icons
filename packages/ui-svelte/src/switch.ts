import type { SwitchSize } from "@zerx-ui/core/switch";
import type { HTMLAttributes } from "svelte/elements";

export { default as Switch } from "./Switch.svelte";
export type { SwitchSize };

export type SwitchProps = Omit<HTMLAttributes<HTMLDivElement>, "children" | "onchange"> & {
  label: string;
  checked?: boolean;
  defaultChecked?: boolean;
  onCheckedChange?: (checked: boolean) => void;
  disabled?: boolean;
  size?: SwitchSize;
  ref?: HTMLDivElement | null;
};
