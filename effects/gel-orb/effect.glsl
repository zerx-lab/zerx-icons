// 半透明的软体:大块的明暗缓缓对流,一道焦散的光带反向穿过,给玻璃一个可以折弯的东西。
vec4 effect(vec2 p) {
  vec2 q = p / R;
  float k = min(length(q), 1.0);
  float z = sqrt(1.0 - k * k);
  float t = TIME * 0.8;
  vec2 s = turn(q * 1.15 * DENSITY, 0.16 * sin(t * 0.3));
  vec2 drift = vec2(fbm(s * 1.1 + vec2(t * 0.08, t * -0.05)), fbm(s * 1.3 + vec2(6.0, t * 0.07))) - 0.5;
  s += drift * (1.3 + 0.6 * LEVEL) * WARP;
  float body = smoothstep(0.24, 0.78, fbm(s * 1.25 + 2.0));
  float wander = s.y * 2.7 + 0.9 * sin(s.x * 1.9 - t * 0.5) + 0.5 * sin((s.x - s.y) * 1.3 + t * 0.35);
  float light = pow(saturate(1.0 - abs(sin(wander))), SHARPNESS) * CAUSTICS;

  vec3 color = depths(0.18 + 0.52 * body + 0.3 * light, 0.3);
  color = mix(color, vec3(1.0), saturate(0.4 * pow(light, 2.0)));
  color *= 0.74 + 0.26 * z;
  color = mix(color, lift(C3, 0.9), 0.4 * smoothstep(0.3, 1.0, k) * smoothstep(0.2, 1.0, q.y));
  // 中间略透,底色能映上来。
  return paint(min(color, vec3(1.0)), cover(length(p) - R) * mix(0.86, 1.0, smoothstep(0.2, 0.9, k)));
}
