import type { Icon as IconData, IconOptions } from "@zerx-icons/core";
import type { Component } from "svelte";
import type { SVGAttributes } from "svelte/elements";

export interface IconProps extends Omit<SVGAttributes<SVGSVGElement>, keyof IconOptions | "children">, IconOptions {
  icon: IconData;
}
export declare const Icon: Component<IconProps>;
