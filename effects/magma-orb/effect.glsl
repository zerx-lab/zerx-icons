// 转动的岩石球,裂缝里透出熔岩;越热的地方越接近第三种颜色。
vec4 effect(vec2 p) {
  vec2 q = p / R;
  float k = min(length(q), 1.0);
  float z = sqrt(1.0 - k * k);
  vec2 around = turn(vec2(q.x, z), TIME * 0.28);
  vec3 n = vec3(around.x, q.y, around.y);

  float scale = mix(1.7, 2.3, DETAIL) * DENSITY;
  vec3 drift = vec3(0.0, TIME * -0.12, 3.0);
  float warp = noise3(n * scale * 1.2 + drift + vec3(9.0, 2.0, 5.0));
  float plates = noise3(n * scale + drift + vec3(warp * 1.3));
  float fine = noise3(n * scale * 2.6 - drift + vec3(warp));
  float crack = 1.0 - abs(2.0 * plates - 1.0);
  float vein = 1.0 - abs(2.0 * fine - 1.0);
  float pulse = 0.85 + 0.15 * sin(TIME * 2.2 + warp * 6.0);
  float heat = (pow(crack, SHARPNESS) + 0.38 * pow(vein, 9.0) * crack) * HEAT * (0.75 + 0.6 * LEVEL) * pulse;

  vec3 rock = mix(C1 * 0.16, C1 * 0.42, fine * (0.35 + 0.65 * saturate(-q.y * 0.6 + z * 0.6)));
  vec3 color = mix(rock, lift(C1, 0.3), smoothstep(0.08, 0.4, heat));
  color = mix(color, lift(C2, 0.65), smoothstep(0.3, 0.68, heat));
  color = mix(color, lift(C3, 0.95), smoothstep(0.62, 1.05, heat));
  color = mix(color, lift(C2, 0.4), 0.7 * pow(k, 7.0));
  vec4 ball = paint(color, cover(length(p) - R));

  float halo = exp(-max(length(p) - R, 0.0) * 18.0) * (0.35 + 0.25 * LEVEL) * pulse;
  return over(ball, paint(mix(C1, C2, 0.5), halo * smoothstep(0.0, 0.12, 1.0 - max(abs(p.x), abs(p.y)))));
}
