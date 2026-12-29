// 熔流绕着中心盘旋,越往里转得越多;两团暗流互相推挤,缝里透出亮焰。
vec4 effect(vec2 p) {
  vec2 q = p / R;
  float k = min(length(q), 1.0);
  float z = sqrt(1.0 - k * k);
  float t = TIME;
  vec2 s = turn(q * 1.25 * DENSITY, SWIRL * (1.9 * (1.0 - k) + 0.14 * sin(t * 0.5 + k * 4.0)) + t * 0.09);
  float low = fbm(s * 1.2 + vec2(t * 0.1, 5.0));
  float high = fbm(turn(s, 2.0) * 1.5 + vec2(low * 1.6, t * -0.12));
  vec2 w = s + vec2(low - 0.5, high - 0.5) * 1.8 * WARP;
  float melt = fbm(w * 1.3 + vec2(high * 1.2, t * 0.06));
  float vein = ridge(fbm(w * 1.8 + vec2(4.0, t * 0.08)), SHARPNESS);
  float heat = smoothstep(0.24, 1.02, melt * 0.9 + vein * (0.3 + 0.34 * LEVEL)) * (0.95 + 0.05 * sin(t * 1.3 + melt * 9.0));

  vec3 color = depths(heat, 0.22);
  color = mix(color, vec3(1.0), 0.35 * pow(vein, 3.0) * smoothstep(0.5, 0.9, heat));
  color *= 0.7 + 0.3 * z;
  color += lift(C2, 0.6) * (0.34 * pow(k, 7.0));
  return paint(min(color, vec3(1.0)), cover(length(p) - R));
}
