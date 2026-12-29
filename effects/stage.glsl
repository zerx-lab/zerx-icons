// 每个特效外面的一层:形变、玻璃罩、明暗与外发光,以及空闲状态和声音的影响。入口调用 stage,由它调用 effect。
// 共用参数的大写名(GLASS、DEFORM……)由编译器换成参数槽,登记在 compiler/effects.ts。
// SHELL 是玻璃罩的半边长与圆角半径,默认为主体的圆;FIT 是开启玻璃罩时内容缩小的倍数。两者来自各特效的 meta.json。
// 轮廓形变与折射曲线改写自 LerSent001/orb(MIT),声明见 effects/NOTICE。

/** 到玻璃罩边缘的有向距离:圆角方,圆是它的特例。 */
float shell(vec2 p) {
  vec2 corner = abs(p) - vec2(SHELL.x - SHELL.y);
  return length(max(corner, vec2(0.0))) + min(max(corner.x, corner.y), 0.0) - SHELL.y;
}
/** 玻璃罩在 p 处朝外的方向。 */
vec2 outward(vec2 p) {
  float e = 0.01;
  vec2 slope = vec2(shell(p + vec2(e, 0.0)) - shell(p - vec2(e, 0.0)), shell(p + vec2(0.0, e)) - shell(p - vec2(0.0, e)));
  return slope / max(length(slope), 0.0001);
}
/** 边缘上朝向光源的一段。 */
float lobe(vec2 n, vec2 light, float cut, float focus) {
  return pow(saturate((dot(n, light) - cut) / (1.0 - cut)), focus);
}
/** 画出特效本身。扭转:中心转得多,边缘不动。 */
vec4 content(vec2 p) {
  float fit = mix(1.0, FIT, step(0.5, GLASS));
  vec2 s = p * fit;
  PX = PX * fit;
  vec4 c = effect(turn(s, 2.6 * TWIST * square(1.0 - min(length(s) / R, 1.0))));
  PX = PX / fit;
  return c;
}
/** 隔着玻璃看到的内容。越靠边取样越往里偏,红与蓝偏得不一样多。 */
vec4 lens(vec2 p, float d) {
  float depth = saturate(-d / SHELL.x);
  vec2 n = outward(p);
  float t = 1.0 - saturate(depth / (0.015 + 0.95 * LENS));
  float bend = pow(max(1.0 - sqrt(max(1.0 - t * t, 0.0)), 0.0), 0.68) * SHELL.x;
  vec2 at = p - n * (1.6 * REFRACTION * bend);
  vec4 c = content(at);
  float split = 0.24 * DISPERSION * (0.3 + REFRACTION) * bend;
  if (split > 0.25 * PX) {
    vec4 warm = content(at - n * split);
    vec4 cool = content(at + n * split);
    c = vec4(warm.r, c.g, cool.b, max(c.a, max(warm.a, cool.a)));
  }

  float edge = pow(1.0 - smoothstep(0.0, max(0.03 + 0.07 * RIM, 3.0 * PX), depth), 1.6);
  float shadow = edge * (0.03 + 0.3 * RIM) * saturate(dot(n, vec2(0.45, 0.89)));
  c = over(paint(C1 * 0.2, shadow), c);
  // 内容稀疏时,靠边缘的厚度看出这是一颗球。
  c = over(paint(mix(C2, vec3(1.0), 0.75), 0.02 + 0.14 * pow(1.0 - depth, 6.0) + 0.42 * edge * (0.25 + REFRACTION)), c);
  float fringe = edge * DISPERSION * (0.9 + 0.8 * RIM);
  c = over(paint(mix(C1, vec3(1.0), 0.4), fringe * lobe(n, vec2(0.841, -0.541), -0.32, 1.8)), c);
  c = over(paint(mix(C3, vec3(1.0), 0.4), fringe * lobe(n, vec2(-0.622, 0.783), -0.28, 2.0)), c);
  float shine = edge * (HIGHLIGHT + 0.4 * SOUND.z);
  float key = 1.9 * lobe(n, vec2(-0.682, -0.731), 0.2, 2.6);
  float fill = 1.2 * lobe(n, vec2(0.741, 0.671), 0.4, 3.4);
  return over(paint(vec3(1.0), shine * (key + fill)), c);
}

vec4 stage(vec2 p) {
  float calm = smoothstep(0.0, 1.0, CALM);
  LEVEL = saturate(LEVEL * (1.0 - 0.7 * calm) + 0.6 * SOUND.y);
  float deform = saturate(DEFORM * (1.0 - 0.7 * calm) + 0.4 * SOUND.x);
  float a = atan(p.y, p.x);
  float swell = 0.52 * sin(a * 3.0 + TIME * 0.62) + 0.31 * sin(a * 5.0 - TIME * 0.41 + 1.7) + 0.17 * sin(a * 2.0 + TIME * 0.23 + 3.1);
  float size = SCALE * (1.0 + 0.11 * deform * swell) * (1.0 - 0.07 * BREATHE * (1.0 - cos(TIME * 1.8)));
  vec2 q = p / size;
  PX = PX / size;

  float d = shell(q);
  float inside = cover(d);
  float glass = step(0.5, GLASS) * inside;
  vec4 c = vec4(0.0);
  if (glass < 1.0) {
    c = content(q) * (1.0 - glass);
  }
  if (glass > 0.0) {
    c += lens(q, d) * glass;
  }

  float gray = dot(c.rgb, vec3(0.213, 0.715, 0.072));
  vec3 color = mix(vec3(gray), c.rgb, SATURATION * (1.0 - 0.5 * calm));
  color *= BRIGHTNESS * (1.0 - 0.16 * calm) * (1.0 + 0.3 * SOUND.z);
  float lit = dot(q / R, vec2(-0.54, -0.84));
  color *= 1.0 - 0.75 * SHADE * smoothstep(-0.2, 1.1, -lit);
  color = mix(color, vec3(c.a), 0.32 * SHADE * smoothstep(0.1, 1.1, lit));
  c = vec4(clamp(color, vec3(0.0), vec3(c.a)), c.a);

  float halo = GLOW * (0.7 + 0.3 * SOUND.z) * exp(-max(d, 0.0) / 0.065) * (1.0 - inside);
  c = over(c, paint(lift(C2, 0.6), halo));
  return c * smoothstep(0.0, 0.08, 1.0 - max(abs(p.x), abs(p.y)));
}
