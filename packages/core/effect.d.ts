/** 每个特效都有的参数。 */
export interface StageParams {
  /** 大小,0.4 到 1,默认 1。 */
  scale?: number | undefined;
  /** 轮廓形变,0 到 1。 */
  deform?: number | undefined;
  /** 呼吸,0 到 1。 */
  breathe?: number | undefined;
  /** 扭转,-1 到 1。 */
  twist?: number | undefined;
  /** 亮度,0.2 到 2,默认 1。 */
  brightness?: number | undefined;
  /** 饱和度,0 到 2,默认 1。 */
  saturation?: number | undefined;
  /** 明暗,0 到 1:左上受光,右下落进暗处。 */
  shade?: number | undefined;
  /** 外发光,0 到 1。 */
  glow?: number | undefined;
  /** 玻璃罩。 */
  glass?: boolean | number | undefined;
  /** 玻璃罩的折射强度,0 到 1,默认 0.44。 */
  refraction?: number | undefined;
  /** 玻璃罩的边缘高光,0 到 1,默认 0.28。 */
  highlight?: number | undefined;
  /** 玻璃罩的色散,0 到 1,默认 0.24。 */
  dispersion?: number | undefined;
  /** 玻璃罩折射区的宽度,0 到 1,默认 0.18。 */
  lens?: number | undefined;
  /** 玻璃罩的边缘强度,0 到 1,默认 0.18。 */
  rim?: number | undefined;
}
/** 共用参数加特效自己的参数 `Knob`。 */
export type EffectParams<Knob extends string = never> = StageParams & { [name in Knob]?: number | undefined };

/** `Knob` 是特效自己的参数名。 */
export interface Effect<Knob extends string = never> {
  readonly name: string;
  /** 默认的三种颜色。 */
  readonly colors: readonly [string, string, string];
  /** 起始时刻,也是静止时停住的那一帧,单位秒。 */
  readonly still: number;
  /** 全部参数的默认值。 */
  readonly params: Readonly<Record<keyof StageParams | Knob, number>>;
  readonly glsl: string;
}

/** 低、中、高三个频段的音量,各 0 到 1。 */
export type SoundBands = readonly [low: number, mid: number, high: number];

export interface EffectOptions<Knob extends string = never> {
  /** 一到三种 CSS 颜色,省略时用特效自己的;`currentColor` 跟随文字。 */
  colors?: readonly string[] | undefined;
  /** 活跃程度,0 到 1,默认 0.5;变化会平滑过渡,可以直接接音量。 */
  level?: number | undefined;
  /** 播放速度,默认 1。 */
  speed?: number | undefined;
  /** 停在当前这一帧。 */
  paused?: boolean | undefined;
  /** 空闲:放慢、收敛并褪色;默认 false,即思考中。 */
  idle?: boolean | undefined;
  /** 从空闲到思考中的时长,秒,默认 0.22。 */
  activation?: number | undefined;
  /** 从思考中回到空闲的时长,秒,默认 0.65。 */
  settle?: number | undefined;
  /** 每帧调用一次,取当前的音量:低频推动形变,中频推动流动,高频推动高光。可以直接传 `createSound().read`。 */
  sound?: (() => SoundBands) | undefined;
  /** 外观参数,没写的用特效自己的默认值。 */
  params?: EffectParams<Knob> | undefined;
}

export interface EffectProps<Knob extends string = never> extends EffectOptions<Knob> {
  /** 宽与高,默认 48。 */
  size?: number | string | undefined;
  /** 读屏朗读的名称;省略即装饰性图形。 */
  label?: string | undefined;
}

export interface MountedEffect<Knob extends string = never> {
  /** 换上一组新选项,没写的恢复默认。 */
  update(options: EffectOptions<Knob>): void;
  destroy(): void;
}

export declare function mountEffect<Knob extends string>(canvas: HTMLCanvasElement, effect: Effect<Knob>, options?: EffectOptions<NoInfer<Knob>>): MountedEffect<Knob>;
export declare function effectAttributes(props: Pick<EffectProps, "label">): Record<string, string>;
export declare function effectStyle(props: Pick<EffectProps, "size">): { width: string; height: string };
