// 特效的 Web 运行时。
// 浏览器限制同时存在的 WebGL 上下文(约 16 个),所以全页共用一个,画完一帧再拷进各自的 2D 画布。

const VERTEX = `#version 300 es
void main() {
  gl_Position = vec4(gl_VertexID == 1 ? 3.0 : -1.0, gl_VertexID == 2 ? 3.0 : -1.0, 0.0, 1.0);
}`;
const HEAD = `#version 300 es
precision highp float;
uniform vec2 AREA;
uniform float TIME, ACTIVITY, DETAIL, CALM;
uniform vec3 C1, C2, C3, SOUND;
uniform vec4 P[5];
float LEVEL, PX;
out vec4 result;
float saturate(float x) { return clamp(x, 0.0, 1.0); }
float hash(vec2 p) {
  uvec2 q = uvec2(ivec2(floor(p)));
  uint h = (q.x * 1597334677u) ^ (q.y * 3812015801u);
  h = (h ^ (h >> 16u)) * 2246822519u;
  h = h ^ (h >> 13u);
  return float(h & 16777215u) / 16777215.0;
}
`;
// 末尾加半级噪声,大面积渐变才没有色带。
const TAIL = `
void main() {
  float side = min(AREA.x, AREA.y);
  LEVEL = ACTIVITY;
  PX = 2.0 / side;
  vec2 p = (2.0 * gl_FragCoord.xy - AREA) / side;
  vec4 c = stage(vec2(p.x, -p.y));
  float a = saturate(c.a);
  result = vec4(clamp(c.rgb + (hash(gl_FragCoord.xy) - 0.5) / 255.0 * a, vec3(0.0), vec3(a)), a);
}`;
const UNIFORMS = ["AREA", "TIME", "ACTIVITY", "DETAIL", "CALM", "C1", "C2", "C3", "SOUND", "P"];
const SILENCE = [0, 0, 0];

const smoothstep = (from, to, x) => {
  const t = Math.min(Math.max((x - from) / (to - from), 0), 1);
  return t * t * (3 - 2 * t);
};

// ───────── 共用的 WebGL 画布 ─────────

/** `undefined` 是还没建,`null` 是设备不支持。 */
let stage;

function openStage() {
  const surface = document.createElement("canvas");
  const gl = surface.getContext("webgl2", { alpha: true, antialias: false, depth: false, stencil: false });
  if (!gl) return null;
  const opened = { surface, gl, programs: new Map(), parallel: gl.getExtension("KHR_parallel_shader_compile") };
  gl.bindVertexArray(gl.createVertexArray());
  surface.addEventListener("webglcontextlost", (event) => event.preventDefault());
  surface.addEventListener("webglcontextrestored", () => {
    opened.programs.clear();
    gl.bindVertexArray(gl.createVertexArray());
    for (const player of players) player.dirty = true;
    schedule();
  });
  return opened;
}

/** 编译好才返回;还在后台编译时返回 undefined,下一帧再问。 */
function programFor({ gl, programs, parallel }, effect) {
  let entry = programs.get(effect.name);
  if (!entry) {
    const program = gl.createProgram();
    for (const [type, source] of [[gl.VERTEX_SHADER, VERTEX], [gl.FRAGMENT_SHADER, HEAD + effect.glsl + TAIL]]) {
      const shader = gl.createShader(type);
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program);
    entry = { program, uniforms: undefined };
    programs.set(effect.name, entry);
    if (parallel) return undefined;
  }
  if (!entry.uniforms) {
    if (parallel && !gl.getProgramParameter(entry.program, parallel.COMPLETION_STATUS_KHR)) return undefined;
    if (!gl.getProgramParameter(entry.program, gl.LINK_STATUS)) {
      const log = gl.getAttachedShaders(entry.program).map((shader) => gl.getShaderInfoLog(shader)).join("\n");
      throw new Error(`zerx-icons: ${effect.name}: ${log}`);
    }
    entry.uniforms = Object.fromEntries(UNIFORMS.map((name) => [name, gl.getUniformLocation(entry.program, name)]));
  }
  return entry;
}

// ───────── 颜色 ─────────

let swatch;
/** 任何 CSS 颜色 → 0..1 的 sRGB。 */
function parseColor(color) {
  swatch ??= Object.assign(document.createElement("canvas"), { width: 1, height: 1 }).getContext("2d", { willReadFrequently: true });
  swatch.fillStyle = "#000";
  swatch.fillStyle = color;
  swatch.fillRect(0, 0, 1, 1);
  return [...swatch.getImageData(0, 0, 1, 1).data.slice(0, 3)].map((value) => value / 255);
}

const CURRENT = /^currentcolor$/i;
/** 不足三种时,最后一种补满。 */
function resolveColors(player) {
  const { colors = player.effect.colors } = player.options;
  const list = [0, 1, 2].map((index) => colors[Math.min(index, colors.length - 1)] ?? "currentColor");
  // 继承来的文字颜色没有变化事件;给它一个极短的过渡,过渡结束就是变了。
  if (list.some((color) => CURRENT.test(color))) player.canvas.style.transition = "color 1ms step-end";
  player.colors = list.map((color) => parseColor(CURRENT.test(color) ? getComputedStyle(player.canvas).color : color));
}

/** 按参数槽的次序排好;没写的用特效自己的默认值。 */
function resolveParams({ effect, options: { params }, slots }) {
  let index = 0;
  for (const name in effect.params) slots[index++] = Number(params?.[name] ?? effect.params[name]);
}

// ───────── 播放 ─────────

const players = new Set();
let frame = 0;
let last = 0;
let reduced;

function schedule() {
  frame ||= requestAnimationFrame(tick);
}

function tick(now) {
  frame = 0;
  // 后台标签页回来时不跳帧。
  const elapsed = Math.min((now - last) / 1000, 0.1);
  last = now;
  let again = false;
  for (const player of players) {
    if (!player.visible || player.canvas.width === 0) continue;
    const { level = 0.5, speed = 1, paused = false, idle = false, activation = 0.22, settle = 0.65, sound } = player.options;
    const playing = !paused && !reduced.matches;
    if (playing) {
      const step = elapsed / Math.max(idle ? settle : activation, 0.001);
      player.calm = idle ? Math.min(player.calm + step, 1) : Math.max(player.calm - step, 0);
      // 空闲时放慢。在这里累加,切换状态时画面才不会跳。
      player.time += elapsed * speed * (1 - 0.7 * player.calm);
      player.level += (level - player.level) * (1 - Math.exp(-elapsed / 0.12));
      player.sound = sound?.() ?? SILENCE;
      player.dirty = true;
    } else {
      player.level = level;
      player.calm = idle ? 1 : 0;
      player.sound = SILENCE;
    }
    if (player.dirty) player.dirty = !draw(player);
    again ||= player.dirty || playing;
  }
  if (again) schedule();
}

/** 画好一帧返回 true;着色器还没编译好返回 false。 */
function draw({ canvas, context, effect, time, level, calm, sound, slots, colors, points }) {
  const { width, height } = canvas;
  if (stage === undefined) stage = openStage();
  if (stage === null) {
    fallback(context, width, height, colors);
    return true;
  }
  const { surface, gl } = stage;
  if (gl.isContextLost()) return true;
  const ready = programFor(stage, effect);
  if (!ready) return false;
  if (surface.width < width || surface.height < height) {
    surface.width = Math.max(surface.width, width);
    surface.height = Math.max(surface.height, height);
  }
  const { program, uniforms } = ready;
  gl.viewport(0, 0, width, height);
  gl.useProgram(program);
  gl.uniform2f(uniforms.AREA, width, height);
  gl.uniform1f(uniforms.TIME, time);
  gl.uniform1f(uniforms.ACTIVITY, level);
  gl.uniform1f(uniforms.CALM, calm);
  gl.uniform1f(uniforms.DETAIL, smoothstep(20, 64, points));
  gl.uniform3fv(uniforms.SOUND, sound);
  gl.uniform4fv(uniforms.P, slots);
  colors.forEach((color, index) => gl.uniform3fv(uniforms[`C${index + 1}`], color));
  gl.drawArrays(gl.TRIANGLES, 0, 3);
  context.globalCompositeOperation = "copy";
  context.drawImage(surface, 0, surface.height - height, width, height, 0, 0, width, height);
  return true;
}

/** 没有 WebGL 2 时画一颗静止的渐变球。 */
function fallback(context, width, height, colors) {
  const size = Math.min(width, height);
  const gradient = context.createRadialGradient(width / 2, height / 2 - size * 0.2, 0, width / 2, height / 2, size * 0.42);
  colors.forEach((color, index) => gradient.addColorStop(index / 2, `rgb(${color.map((value) => value * 255).join(" ")})`));
  context.clearRect(0, 0, width, height);
  context.fillStyle = gradient;
  context.beginPath();
  context.arc(width / 2, height / 2, size * 0.4167, 0, 2 * Math.PI);
  context.fill();
}

/**
 * 在画布上播放特效。画布的大小由 CSS 决定;离开视口或系统要求减少动态效果时停住。
 * `update` 换上一组新选项,`destroy` 停止并释放。
 */
export function mountEffect(canvas, effect, options = {}) {
  if (!reduced) {
    reduced = matchMedia("(prefers-reduced-motion: reduce)");
    reduced.addEventListener("change", () => {
      for (const player of players) player.dirty = true;
      schedule();
    });
  }
  const player = {
    canvas,
    effect,
    options,
    context: canvas.getContext("2d"),
    time: effect.still,
    level: options.level ?? 0.5,
    calm: options.idle ? 1 : 0,
    sound: SILENCE,
    slots: new Float32Array(20),
    colors: [],
    points: 0,
    visible: false,
    dirty: true,
  };
  const refresh = () => {
    resolveColors(player);
    player.dirty = true;
    schedule();
  };

  const resize = new ResizeObserver(([entry]) => {
    const { inlineSize, blockSize } = entry.contentBoxSize[0];
    const device = entry.devicePixelContentBoxSize?.[0];
    player.points = Math.min(inlineSize, blockSize);
    canvas.width = Math.round(device?.inlineSize ?? inlineSize * devicePixelRatio);
    canvas.height = Math.round(device?.blockSize ?? blockSize * devicePixelRatio);
    refresh();
  });
  try {
    resize.observe(canvas, { box: "device-pixel-content-box" });
  } catch {
    // Safari 不认识这种盒子。
    resize.observe(canvas);
  }
  const visibility = new IntersectionObserver((entries) => {
    player.visible = entries.at(-1).isIntersecting;
    schedule();
  });
  visibility.observe(canvas);
  const recolor = ({ propertyName }) => {
    if (propertyName === "color") refresh();
  };
  canvas.addEventListener("transitionend", recolor);

  players.add(player);
  resolveColors(player);
  resolveParams(player);
  return {
    update(next) {
      player.options = next;
      resolveParams(player);
      refresh();
    },
    destroy() {
      players.delete(player);
      resize.disconnect();
      visibility.disconnect();
      canvas.removeEventListener("transitionend", recolor);
    },
  };
}

/** `<canvas>` 的无障碍属性:有 `label` 作为图像朗读,没有就对读屏隐藏。 */
export const effectAttributes = ({ label }) => (label ? { role: "img", "aria-label": label } : { "aria-hidden": "true" });

/** 画布的显示大小,默认 48。 */
export function effectStyle({ size = 48 }) {
  const side = typeof size === "number" ? `${size}px` : size;
  return { width: side, height: side };
}
