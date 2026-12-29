import type { Effect, EffectProps } from "@zerx-icons/core/effect";
import type { CanvasHTMLAttributes, DefineComponent } from "vue";

export type { Effect, EffectOptions, EffectParams } from "@zerx-icons/core/effect";
export interface EffectComponentProps<Knob extends string = never> extends EffectProps<Knob> {}
export type EffectComponent<Knob extends string = never> = DefineComponent<EffectComponentProps<Knob> & /* @vue-ignore */ Omit<CanvasHTMLAttributes, keyof EffectProps | "width" | "height">>;

export declare function defineEffect<Knob extends string>(name: string, effect: Effect<Knob>): EffectComponent<Knob>;
