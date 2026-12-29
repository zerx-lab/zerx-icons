// 透明玻璃:中间几乎看不见,厚度都在边缘;两团颜料在里面缓缓打旋,底部聚出一弯亮光。
vec4 effect(vec2 p) {
  vec2 q = p / R;
  float k = min(length(q), 1.0);
  float z = sqrt(1.0 - k * k);
  // 折射:越靠边取样越偏向对侧。
  vec2 s = q * (0.55 + 0.45 * z) * mix(1.0, -0.75, smoothstep(0.86, 1.0, k));

  vec2 w = turn(s, TIME * 0.7 + SWIRL * (1.0 - length(s)));
  float first = exp(-square(length((w - vec2(SPREAD, 0.05)) / vec2(0.4, 0.26))));
  float second = exp(-square(length((w + vec2(SPREAD, 0.02)) / vec2(0.4, 0.26))));
  float ink = saturate((first + second) * INK * (0.75 + 0.5 * LEVEL));
  vec3 dye = (C1 * first + C3 * second) / max(first + second, 0.001);
  dye = mix(dye, vec3(1.0), 0.35 * square(first * second * 4.0));

  float edge = pow(k, 5.0);
  vec4 glass = paint(mix(C2, C1, 0.5 - 0.5 * q.y), 0.1 + 0.1 * k + 0.55 * edge);
  glass = over(paint(dye, ink * (1.0 - 0.6 * edge)), glass);
  // 光从上方穿过球,落在底部内侧。
  float caustic = smoothstep(0.55, 0.93, k) * (1.0 - smoothstep(0.93, 1.0, k)) * smoothstep(0.1, 1.0, q.y / max(k, 0.001));
  glass = over(paint(mix(C1, vec3(1.0), 0.75), caustic * 0.9), glass);
  float line = exp(-square((k - 0.965) / max(0.02, PX))) * (0.35 + 0.5 * smoothstep(0.0, 1.0, -q.y));
  glass = over(paint(vec3(1.0), line + gloss(q)), glass);
  return glass * cover(length(p) - R);
}
