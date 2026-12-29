// 液态金属:轮廓像水滴一样颤动,表面映出摄影棚——上方柔光箱、中间一道暗的地平线、下方反光板。
vec4 effect(vec2 p) {
  float a = atan(p.y, p.x);
  float swell = sin(a * 2.0 + TIME * 1.1) * 0.5 + sin(a * 3.0 - TIME * 1.5 + 1.0) * 0.35 + sin(a * 5.0 + TIME * 2.1) * 0.15;
  float radius = R * (0.95 + WOBBLE * (0.03 + 0.05 * LEVEL) * swell);
  vec2 q = p / radius;
  float k = min(length(q), 1.0);
  float z = sqrt(1.0 - k * k);

  vec2 flow = q * 1.5 * DENSITY + vec2(TIME * 0.28, TIME * -0.2);
  float e = 0.12;
  vec2 bump = vec2(noise(flow + vec2(e, 0.0)) - noise(flow - vec2(e, 0.0)), noise(flow + vec2(0.0, e)) - noise(flow - vec2(0.0, e))) / (2.0 * e);
  vec3 n = normalize(vec3(q + bump * RIPPLES * (0.22 + 0.2 * LEVEL) * (0.3 + z), z + 0.12));
  vec3 r = 2.0 * n.z * n - vec3(0.0, 0.0, 1.0);

  float up = -r.y;
  vec3 color = mix(C1, lift(C2, 0.9), 0.18 + 0.82 * smoothstep(-0.05, 0.75, up));
  color = mix(color, lift(C3, 0.6), 0.85 * smoothstep(0.12, 0.85, r.y));
  color = mix(color, C1 * 0.5, 0.9 * exp(-square((up + 0.06) * 5.5)));
  float box = smoothstep(0.2, 0.34, up) * (1.0 - smoothstep(0.72, 0.86, up)) * (1.0 - smoothstep(0.36, 0.5, abs(r.x + 0.12)));
  color = mix(color, vec3(1.0), 0.9 * box);
  color = mix(color, C1, 0.55 * smoothstep(0.9, 1.0, k) * smoothstep(-0.6, 0.6, up));
  color = mix(color, mix(C3, vec3(1.0), 0.6), 0.8 * smoothstep(0.86, 0.97, k) * smoothstep(0.35, 0.95, q.y));
  return paint(color, cover(length(p) - radius));
}
