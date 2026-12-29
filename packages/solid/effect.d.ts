import type { Effect, EffectProps } from "@zerx-icons/core/effect";
import type { Component, JSX } from "solid-js";

export type { Effect, EffectOptions, EffectParams } from "@zerx-icons/core/effect";
export interface EffectComponentProps<Knob extends string = never> extends Omit<JSX.CanvasHTMLAttributes<HTMLCanvasElement>, keyof EffectProps | "children" | "width" | "height">, EffectProps<Knob> {}
export type EffectComponent<Knob extends string = never> = Component<EffectComponentProps<Knob>>;

export declare function defineEffect<Knob extends string>(name: string, effect: Effect<Knob>): EffectComponent<Knob>;
