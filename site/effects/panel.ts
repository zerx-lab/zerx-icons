// 特效详情里的参数面板:声音、状态、动态、颜色、图案、形状与玻璃罩。
import type { EffectOptions } from "../../packages/core/effect.js";
import { createSound } from "../../packages/core/sound.js";
import type { EffectInfo, ParamGroup } from "../effects-data.ts";
import type { MessageKey } from "../i18n.ts";
import { caption, create, element, language, radio, text } from "../shared.ts";

/** 一个特效改动过的选项;没有的键就是没改过。 */
export interface Settings extends Pick<EffectOptions, "level" | "speed" | "idle" | "activation" | "settle"> {
  colors?: string[];
  params: Record<string, number>;
}
export interface PanelTarget {
  info: EffectInfo;
  settings: Settings;
  /** 没有改过颜色与活跃度时正在用的值。 */
  colors: readonly string[];
  level: number;
}

interface Range {
  min: number;
  max: number;
  step: number;
}

let ids = 0;
/** 滑块配一个可以直接输入的数值。 */
function slider(title: string, { min, max, step }: Range, value: number, write: (value: number) => void) {
  const id = `slider-${ids++}`;
  const label = create("label", "", title);
  const range = create("input");
  const number = create("input");
  Object.assign(range, { type: "range", id, min, max, step, value });
  Object.assign(number, { type: "number", min, max, step, value, ariaLabel: title });
  label.htmlFor = id;
  const paint = () => range.style.setProperty("--progress", `${((range.valueAsNumber - min) / (max - min)) * 100}%`);
  range.addEventListener("input", () => {
    number.value = range.value;
    paint();
    write(range.valueAsNumber);
  });
  // 输入完再生效,打到一半的数不算;超出范围的由滑块收回来。
  number.addEventListener("change", () => {
    if (!Number.isNaN(number.valueAsNumber)) range.value = number.value;
    number.value = range.value;
    paint();
    write(range.valueAsNumber);
  });
  paint();
  return create("div", "slider", label, number, range);
}

/** 可折叠的一节;折叠状态在换特效与换语言后保持。 */
function section(key: MessageKey, open: boolean) {
  const body = create("div", "body");
  const node = create("details", "", create("summary", "", caption(key)), body);
  node.open = open;
  element("sections").append(node);
  return { node, body };
}

/** 颜色选择框只认 `#rrggbb`;`currentColor` 换成此刻的文字颜色。 */
function hex(color: string) {
  if (color.startsWith("#")) return color.toLowerCase();
  const channels = getComputedStyle(document.body).color.match(/\d+/g) ?? [];
  return `#${channels.slice(0, 3).map((channel) => Number(channel).toString(16).padStart(2, "0")).join("")}`;
}

// ───────── 声音 ─────────

const status = create("p", "quiet");
status.role = "status";
const player = create("audio");
player.controls = true;
player.hidden = true;
const bars = [create("i"), create("i"), create("i")];
const meter = create("div", "meter", ...bars);
meter.ariaHidden = "true";

type Source = "microphone" | "file";
let source: Source | undefined;
const using = (candidate: Source) => source === candidate;
let meterFrame = 0;
const sound = createSound({ onend: () => listen(undefined) });

const microphone = create("button", "button", caption("microphone"));
microphone.type = "button";
const file = create("input", "sr-only");
Object.assign(file, { type: "file", accept: "audio/*" });
const fileButton = create("label", "button", file, caption("audioFile"));

function drawMeter() {
  const bands = sound.read();
  bars.forEach((bar, index) => bar.style.setProperty("--volume", String(bands[index])));
  // 停下后等余音落尽。
  meterFrame = source || bands.some((band) => band > 0.001) ? requestAnimationFrame(drawMeter) : 0;
}
function listen(next: Source | undefined, message?: MessageKey) {
  source = next;
  if (next !== "microphone") microphone.ariaPressed = "false";
  if (next !== "file") {
    player.pause();
    player.hidden = true;
  }
  status.textContent = message ? text(message) : "";
  status.dataset["i18n"] = message ?? "";
  if (!message) delete status.dataset["i18n"];
  if (next) meterFrame ||= requestAnimationFrame(drawMeter);
}
microphone.addEventListener("click", async () => {
  if (using("microphone")) {
    sound.stop();
    listen(undefined);
    return;
  }
  listen("microphone");
  microphone.ariaPressed = "true";
  try {
    await sound.microphone();
  } catch {
    // 等待授权时可能已经改用音频文件。
    if (using("microphone")) listen(undefined, "microphoneFailed");
  }
});
file.addEventListener("change", async () => {
  const [chosen] = file.files ?? [];
  // 清空后再选同一个文件也会触发。
  file.value = "";
  if (!chosen) return;
  URL.revokeObjectURL(player.src);
  player.src = URL.createObjectURL(chosen);
  player.ariaLabel = chosen.name;
  listen("file");
  player.hidden = false;
  try {
    sound.media(player);
    await player.play();
  } catch (error) {
    // 浏览器不许自动播放时留着播放器,由用户按播放键。
    if (using("file") && error instanceof DOMException && error.name === "NotSupportedError") {
      sound.stop();
      listen(undefined, "audioFailed");
    }
  }
});

/** 特效每帧读取的音量。 */
export const readSound = sound.read;
/** 关闭弹窗时停用麦克风与播放。 */
export function stopSound() {
  sound.stop();
  listen(undefined);
}

// ───────── 面板 ─────────

const audio = section("soundSection", true);
const state = section("stateSection", true);
const motion = section("motionSection", true);
const colors = section("colorSection", true);
const pattern = section("patternSection", true);
const shape = section("shapeSection", false);
const glass = section("glassSection", true);

/** 画出一个特效的全部参数;每次改动直接写进 `target.settings`,再调用 `change`。 */
export function renderPanel(target: PanelTarget, change: () => void) {
  const { info, settings } = target;
  const set = (values: Partial<Settings>) => {
    Object.assign(settings, values);
    change();
  };
  const valueOf = (name: string, fallback: number) => settings.params[name] ?? fallback;
  const sliders = (group: ParamGroup) =>
    info.params
      .filter((param) => param.group === group && param.name !== "glass")
      .map((param) =>
        slider(param.title[language], param, valueOf(param.name, param.value), (value) => {
          // 调回默认值等于没改过,代码里就不再写它。
          if (value === param.value) delete settings.params[param.name];
          else settings.params[param.name] = value;
          change();
        }),
      );

  audio.body.replaceChildren(
    create("p", "quiet", caption("soundNote")),
    create("div", "actions", microphone, fileButton),
    player,
    status,
    meter,
    slider(text("soundGain"), { min: 0, max: 2, step: 0.05 }, sound.gain, (value) => {
      sound.gain = value;
    }),
  );

  const choices = create("fieldset", "segments", create("legend", "sr-only", caption("stateSection")));
  for (const [key, idle] of [["idleState", true], ["thinkingState", false]] as const) {
    const choice = radio("effect-state", key, () => set({ idle }), caption(key));
    choice.querySelector("input")?.toggleAttribute("checked", idle === (settings.idle ?? false));
    choices.append(choice);
  }
  state.body.replaceChildren(
    choices,
    slider(text("activation"), { min: 0.05, max: 0.8, step: 0.01 }, settings.activation ?? 0.22, (activation) => set({ activation })),
    slider(text("settle"), { min: 0.1, max: 2, step: 0.05 }, settings.settle ?? 0.65, (settle) => set({ settle })),
  );
  motion.body.replaceChildren(
    slider(text("speed"), { min: 0, max: 3, step: 0.01 }, settings.speed ?? 1, (speed) => set({ speed })),
    slider(text("level"), { min: 0, max: 1, step: 0.01 }, settings.level ?? target.level, (level) => set({ level })),
  );

  const shown = settings.colors ?? target.colors;
  const picked = [0, 1, 2].map((index) => hex(shown[Math.min(index, shown.length - 1)] ?? "currentColor"));
  const pickers = picked.map((color, index) => {
    const input = create("input");
    Object.assign(input, { type: "color", value: color, ariaLabel: `${text("tintLabel")} ${index + 1}` });
    input.addEventListener("input", () => {
      picked[index] = input.value;
      set({ colors: [...picked] });
    });
    return input;
  });
  colors.body.replaceChildren(create("div", "pickers", ...pickers), ...sliders("color"));
  pattern.body.replaceChildren(...sliders("pattern"));
  pattern.node.hidden = pattern.body.childElementCount === 0;
  shape.body.replaceChildren(...sliders("shape"));

  const own = info.params.find(({ name }) => name === "glass")?.value ?? 0;
  const toggle = create("input");
  Object.assign(toggle, { type: "checkbox", role: "switch", checked: valueOf("glass", own) > 0 });
  const details = create("fieldset", "", create("legend", "sr-only", caption("glassSection")), ...sliders("glass"));
  details.disabled = !toggle.checked;
  toggle.addEventListener("change", () => {
    const value = Number(toggle.checked);
    if (value === own) delete settings.params["glass"];
    else settings.params["glass"] = value;
    details.disabled = !toggle.checked;
    change();
  });
  glass.body.replaceChildren(create("label", "switch", toggle, caption("enableGlass")), details);
}
