// 抛光金属的条状反光。红、绿、蓝三路错开一点取样,明暗交界处才有彩边。
float gleam(float field) {
  float wave = 0.5 + 0.5 * cos(field);
  float edge = 0.05 + 0.4 * ROUGHNESS;
  float plate = smoothstep(0.5 - edge, 0.5 + edge, wave);
  float streak = pow(wave, mix(16.0, 3.0, ROUGHNESS));
  return saturate(0.05 + 0.3 * wave + 0.3 * plate + 0.4 * streak);
}
vec4 effect(vec2 p) {
  vec2 q = p / R;
  float k = min(length(q), 1.0);
  float z = sqrt(1.0 - k * k);
  float t = TIME * 0.6;
  vec2 s = turn(q * (1.3 - 0.3 * z), ANGLE * TAU / 360.0);
  s = vec2(s.x * mix(1.5, 0.7, STRETCH), s.y * mix(0.7, 1.5, STRETCH));
  float sway = 0.3 * sin(s.y * 1.8 - t) + 0.13 * sin(s.y * 3.4 + s.x * 1.6 + t * 1.7);
  float swell = (0.7 + 0.6 * LEVEL) * (noise(s * 1.5 + vec2(t * 0.5, 4.0)) - 0.5);
  float field = (s.x + EVOLVE * (sway + swell)) * BANDS * 2.3 + t * 1.3;
  float shift = SPLIT * 0.62;
  vec3 tone = vec3(gleam(field + shift), gleam(field), gleam(field - shift));
  float brushed = noise(vec2(s.x * 3.0, s.y * 90.0)) - 0.5;
  tone += brushed * 0.14 * ROUGHNESS * DETAIL;

  vec3 color = mix(C1 * 0.3, lift(C2, 0.95), clamp(tone, vec3(0.0), vec3(1.0)));
  // 地面的反光从下方托一点第三种颜色。
  color = mix(color, C3, 0.3 * smoothstep(0.1, 1.0, q.y) * (0.3 + 0.7 * k));
  color *= 0.8 + 0.2 * z;
  color = mix(color, vec3(1.0), 0.45 * pow(k, 8.0) * smoothstep(0.0, 0.9, -q.y));
  return paint(min(color, vec3(1.0)), cover(length(p) - R));
}
