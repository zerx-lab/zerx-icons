import type { Icon as IconData, IconOptions } from "@zerx-icons/core";
import type { Effect as EffectData, EffectProps as EffectOptions, EffectParams } from "@zerx-icons/core/effect";
import type { Component } from "svelte";
import type { HTMLCanvasAttributes, SVGAttributes } from "svelte/elements";

export interface IconProps extends Omit<SVGAttributes<SVGSVGElement>, keyof IconOptions | "children">, IconOptions {
  icon: IconData;
}
export declare const Icon: Component<IconProps>;

export interface EffectProps<Knob extends string = string> extends Omit<HTMLCanvasAttributes, keyof EffectOptions | "children" | "width" | "height">, Omit<EffectOptions, "params"> {
  effect: EffectData<Knob>;
  params?: EffectParams<NoInfer<Knob>> | undefined;
}
export declare const Effect: {
  <Knob extends string>(...args: Parameters<Component<EffectProps<Knob>>>): ReturnType<Component<EffectProps<Knob>>>;
};
