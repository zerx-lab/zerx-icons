import type { Effect, EffectProps } from "@zerx-icons/core/effect";
import type { ComponentPropsWithoutRef, ForwardRefExoticComponent, RefAttributes } from "react";

export type { Effect, EffectOptions, EffectParams } from "@zerx-icons/core/effect";
export type EffectComponentProps<Knob extends string = never> = EffectProps<Knob> & Omit<ComponentPropsWithoutRef<"canvas">, keyof EffectProps | "children" | "width" | "height">;
export type EffectComponent<Knob extends string = never> = ForwardRefExoticComponent<EffectComponentProps<Knob> & RefAttributes<HTMLCanvasElement>>;

export declare function defineEffect<Knob extends string>(name: string, effect: Effect<Knob>): EffectComponent<Knob>;
