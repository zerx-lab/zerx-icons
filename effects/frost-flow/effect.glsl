// 冰面下的雾:大片冷色缓慢翻涌,细白的霜纹沿着流向裂开。
vec4 effect(vec2 p) {
  vec2 q = p / R;
  float k = min(length(q), 1.0);
  float z = sqrt(1.0 - k * k);
  float t = TIME * 1.3;
  vec2 s = q * (1.3 - 0.3 * z) * 1.25 * DENSITY + vec2(0.0, t * 0.05);
  vec2 drift = vec2(fbm(s * 1.1 + vec2(t * 0.09, 0.0)), fbm(s * 1.1 + vec2(6.8, t * -0.08))) - 0.5;
  s += drift * (1.5 + 0.7 * LEVEL) * WARP;
  float body = smoothstep(0.22, 0.76, fbm(s * 1.35 + vec2(t * 0.04, 2.0)));
  float vein = ridge(fbm(s * 2.2 + vec2(3.1, t * -0.05)), SHARPNESS * 1.6);

  vec3 color = ramp(0.08 + 0.92 * body);
  color *= 0.84 + 0.16 * body;
  color = mix(color, lift(C3, 0.95), VEINS * vein);
  color = mix(color, vec3(1.0), 0.5 * VEINS * pow(vein, 3.0));
  color *= 1.0 - 0.2 * smoothstep(0.5, 1.0, k) * smoothstep(-0.3, 0.9, q.y);
  color = mix(color, vec3(1.0), 0.45 * pow(k, 7.0) * smoothstep(-0.2, 0.9, -q.y));
  return paint(min(color, vec3(1.0)), cover(length(p) - R));
}
