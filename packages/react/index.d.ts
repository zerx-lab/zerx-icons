import type { Icon, IconOptions } from "@zerx-icons/core";
import type { ForwardRefExoticComponent, RefAttributes, SVGAttributes } from "react";

export interface IconProps extends Omit<SVGAttributes<SVGSVGElement>, keyof IconOptions | "children" | "dangerouslySetInnerHTML">, IconOptions {}
export type IconComponent = ForwardRefExoticComponent<IconProps & RefAttributes<SVGSVGElement>>;

export declare function createIcon(name: string, icon: Icon): IconComponent;
