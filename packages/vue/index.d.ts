import type { Icon, IconOptions } from "@zerx-icons/core";
import type { DefineComponent, SVGAttributes } from "vue";

export interface IconProps extends IconOptions {}
export type IconComponent = DefineComponent<IconProps & /* @vue-ignore */ Omit<SVGAttributes, keyof IconOptions | "innerHTML">>;

export declare function createIcon(name: string, icon: Icon): IconComponent;
