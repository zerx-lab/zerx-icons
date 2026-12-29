export interface Icon {
  readonly name: string;
  readonly style: "line" | "solid" | "duotone" | "color";
  /** `<svg>` 的内容。 */
  readonly body: string;
  /** 描边风格的默认线宽,单位是 24 网格。 */
  readonly strokeWidth?: number;
}

export interface IconOptions {
  /** 宽与高,默认 24。 */
  size?: number | string | undefined;
  /** 读屏朗读的名称;省略即装饰性图标。 */
  label?: string | undefined;
  /** 线宽,只对 `line` 与 `duotone` 有效。 */
  strokeWidth?: number | string | undefined;
}

export interface SvgOptions extends IconOptions {
  /** 单色风格的颜色,默认跟随文字。 */
  color?: string;
  class?: string;
  /** 同一图标在页面里出现多次时,给每一处不同的值。 */
  id?: string;
}

export declare function attributes(icon: Icon, options?: IconOptions): Record<string, string | number | undefined>;
export declare function body(icon: Icon, id?: string): string;
export declare function toSvg(icon: Icon, options?: SvgOptions): string;
