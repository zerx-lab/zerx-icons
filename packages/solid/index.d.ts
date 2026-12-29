import type { Icon, IconOptions } from "@zerx-icons/core";
import type { Component, JSX } from "solid-js";

export interface IconProps extends Omit<JSX.SvgSVGAttributes<SVGSVGElement>, keyof IconOptions | "children" | "innerHTML">, IconOptions {}
export type IconComponent = Component<IconProps>;

export declare function createIcon(name: string, icon: Icon): IconComponent;
