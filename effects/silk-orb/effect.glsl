// 反复扭曲坐标,得到绸缎一样的长褶皱;褶的一侧受光,另一侧落进暗处。
vec4 effect(vec2 p) {
  vec2 q = p / R;
  float k = min(length(q), 1.0);
  float z = sqrt(1.0 - k * k);
  vec2 s = q * (1.35 - 0.35 * z) * 1.25 * FOLDS;
  float t = TIME * 0.55;
  float depth = DRAPE * (0.55 + 0.35 * LEVEL);
  for (int i = 1; i < 5; i++) {
    float f = float(i);
    s.x += depth / f * sin(f * 1.7 * s.y + t + f * 1.3);
    s.y += depth / f * cos(f * 1.5 * s.x - t * 0.8 + f * 2.1);
  }
  float fold = 0.5 + 0.5 * sin(s.x * 1.5 + s.y * 1.1);
  float slope = cos(s.x * 1.5 + s.y * 1.1);
  float cross_fold = 0.5 + 0.5 * sin(s.y * 1.9 - s.x * 0.6 + 1.0);

  vec3 color = mix(C1, lift(C2, 0.55), smoothstep(0.05, 0.8, fold));
  color = mix(color, lift(C3, 0.9), 0.9 * smoothstep(0.45, 1.0, cross_fold * (0.55 + 0.45 * fold)));
  color *= 0.9 + 0.14 * slope;
  color = mix(color, vec3(1.0), SHEEN * pow(saturate(fold * 0.5 + 0.5 * slope), 6.0));

  color *= 1.0 - 0.28 * smoothstep(0.55, 1.0, k) * smoothstep(-0.4, 0.9, q.y);
  color = mix(color, vec3(1.0), 0.5 * pow(k, 9.0) * smoothstep(-0.1, 0.9, -q.y) + 0.4 * gloss(q));
  return paint(min(color, vec3(1.0)), cover(length(p) - R));
}
