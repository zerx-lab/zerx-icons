// 乳白的宝石:色彩分成一片片,转动时各自明灭,片与片之间融进乳色。
vec4 effect(vec2 p) {
  vec2 q = p / R;
  float k = min(length(q), 1.0);
  float z = sqrt(1.0 - k * k);
  float t = TIME * 0.7;
  vec2 s = q * (1.35 - 0.35 * z) * 1.5 * DENSITY;
  for (int i = 1; i < 6; i++) {
    float f = float(i);
    s.x += WARP * 0.42 / f * sin(f * 1.5 * s.y + t * 0.6 + f * 2.2);
    s.y += WARP * 0.42 / f * cos(f * 1.3 * s.x - t * 0.5 + f * 1.1);
  }
  float hue = 0.22 * s.x + 0.3 * s.y + 0.35 * noise(s * 0.9 + vec2(t * 0.2, 9.0)) + 0.25 * (1.0 - z);
  // 每片有自己的反光角度,亮起的时刻不同。
  float patch_light = noise(s * 1.7 + vec2(3.0, t * 0.35));
  float flash = smoothstep(0.4, 0.85, patch_light + 0.14 * sin(t * 1.4 + hue * 12.0) + 0.12 * LEVEL);

  vec3 vivid = lift(palette(hue), 0.8);
  vec3 cream = mix(lift(palette(hue + 0.25), 0.9), vec3(1.0), 0.62);
  vec3 color = mix(vivid, cream, saturate(MILK * 1.5 * (1.0 - 0.6 * flash)));
  color = mix(color, lift(palette(hue + 0.12), 0.6), saturate(0.55 * flash * FIRE));
  color = mix(color, vec3(1.0), saturate(0.3 * FIRE * pow(flash, 4.0)));
  color *= 0.9 + 0.1 * sin(hue * 9.0 + 0.6);
  color *= 1.0 - 0.24 * smoothstep(0.45, 1.0, k) * smoothstep(-0.3, 0.9, q.y);
  color = mix(color, vec3(1.0), 0.4 * pow(k, 7.0) * smoothstep(-0.2, 0.9, -q.y));
  return paint(min(color, vec3(1.0)), cover(length(p) - R));
}
