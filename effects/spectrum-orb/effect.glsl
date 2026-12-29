// 玻璃球里四缕光波起伏,相交处发白。边缘一圈向内取样,才有厚玻璃的感觉。
vec4 effect(vec2 p) {
  vec2 q = p / R;
  float k = length(q);
  float rim = smoothstep(0.6, 1.0, k);
  vec2 s = q * (1.0 - 0.5 * rim * rim);

  float envelope = square(cos(min(abs(s.x) * 1.1, 1.0) * TAU * 0.25));
  float width = mix(0.06, 0.026, DETAIL) * THICKNESS;
  vec3 light = vec3(0.0);
  for (int i = 0; i < 7; i++) {
    float f = float(i);
    if (f >= STRANDS) {
      break;
    }
    float swell = 0.6 + 0.4 * sin(TIME * 0.9 + f * 1.9);
    float y = envelope * AMPLITUDE * (0.36 + 0.4 * LEVEL) * swell * sin(s.x * (2.7 + 0.4 * f) + TIME * (1.6 + 0.2 * f) + f * 1.5);
    float line = width / (abs(s.y - y) + width);
    float gap = max(max(s.y - max(y, 0.0), min(y, 0.0) - s.y), 0.0);
    float petal = 0.05 / (gap + 0.05) * envelope;
    light += lift(palette(f / 3.0 + s.x * 0.14 + 0.02), 0.85) * (line * line * 1.7 + line * 0.3 + petal * 0.8) * (0.12 + 0.88 * envelope);
  }

  vec3 body = mix(ramp(0.5 + 0.6 * s.x), C1, 0.35) * (0.1 + 0.16 * smoothstep(-0.2, 1.0, s.y) + 0.34 * rim * rim);
  // 提高饱和度再压缩,重叠处仍会收敛到白。
  float gray = dot(light, vec3(0.3, 0.5, 0.2));
  light = max(mix(vec3(gray), light, 1.5), vec3(0.0));
  vec3 color = 1.0 - (1.0 - body) * exp(-1.2 * light);
  color += mix(palette(0.5 + 0.25 * q.x + TIME * 0.05), vec3(1.0), 0.35) * pow(min(k, 1.0), 14.0) * (0.5 - 0.3 * q.y);
  color += vec3(gloss(q) * 0.55);

  vec4 ball = paint(min(color, vec3(1.0)), cover(length(p) - R));
  float halo = exp(-max(length(p) - R, 0.0) * 17.0) * (0.22 + 0.3 * LEVEL);
  return over(ball, paint(palette(0.12 + 0.2 * p.x + TIME * 0.05), halo * smoothstep(0.0, 0.12, 1.0 - max(abs(p.x), abs(p.y)))));
}
