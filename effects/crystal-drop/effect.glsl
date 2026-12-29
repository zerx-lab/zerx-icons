// 深水里的亮流:两路方向不同的漂移推着纹理,再各剪切一次,宽大的液团才不会碎。
vec4 effect(vec2 p) {
  vec2 q = p / R;
  float k = min(length(q), 1.0);
  float z = sqrt(1.0 - k * k);
  float t = TIME * 0.9;
  vec2 s = turn(q * (1.3 - 0.3 * z) * 1.2 * DENSITY, 0.1 * sin(t * 0.2) - 0.3);
  vec2 drift = vec2(fbm(s * 1.2 + vec2(t * 0.11, 3.0)), fbm(turn(s, 1.1) * 1.5 + vec2(8.0, t * 0.09))) - 0.5;
  s += drift * (1.1 + 0.8 * LEVEL) * WARP;
  s.x += 0.12 * WARP * sin(s.y * 2.3 + t * 0.4);
  s.y += 0.14 * WARP * sin(s.x * 1.5 - t * 0.3);
  float body = fbm(s * 1.3 + vec2(t * 0.05, 1.7));
  float vein = ridge(fbm(s * 1.9 + vec2(2.7, t * -0.06)), SHARPNESS);
  float value = smoothstep(0.2, 0.86, mix(body, 0.6 * body + 0.52 * vein, VEINS));

  vec3 color = depths(value, 0.2);
  color *= 0.66 + 0.34 * z;
  float key = pow(saturate(dot(vec3(q, z), vec3(-0.4, -0.52, 0.755))), 5.0);
  color = mix(color, vec3(1.0), 0.16 * key);
  color += lift(C2, 0.6) * (0.3 * pow(k, 8.0));
  return paint(min(color, vec3(1.0)), cover(length(p) - R));
}
