import type { SoundBands } from "./effect.js";

export interface Sound {
  /** 响应强度,默认 1,随时可改。 */
  gain: number;
  /** 请求麦克风;须由点击触发。用户拒绝时抛出 `NotAllowedError`。 */
  microphone(): Promise<void>;
  /** 跟随一个 `<audio>` 或 `<video>`,照常出声;播放须由点击触发。跨域的媒体要允许 CORS,否则只有静音。 */
  media(element: HTMLMediaElement): void;
  /** 断开当前的来源;停用麦克风。 */
  stop(): void;
  /** 释放音频设备,之后不能再用。 */
  close(): Promise<void>;
  /** 此刻低、中、高三个频段的音量,给特效的 `sound`。 */
  read(): SoundBands;
}

export interface SoundOptions {
  gain?: number | undefined;
  /** 麦克风被拔掉或收回权限时调用。 */
  onend?: (() => void) | undefined;
}

export declare function createSound(options?: SoundOptions): Sound;
