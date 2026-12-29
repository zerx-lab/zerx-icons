// 几条丝带由成列的粒子织成,一边扭转一边起伏;扭到侧面时粒子叠在一起,亮成一道折线。
vec4 effect(vec2 p) {
  vec4 sum = vec4(0.0);
  float pitch = max(0.04 / DENSITY, 3.0 * PX);
  float x = floor(p.x / pitch + 0.5) * pitch;
  float span = sqrt(max(1.0 - square(x / (0.95 * R)), 0.0));
  float rows = floor(mix(3.0, 9.0, DETAIL) * mix(1.0, DENSITY, 0.5));
  for (int i = 0; i < 6; i++) {
    float f = float(i);
    if (f >= RIBBONS) {
      break;
    }
    float phase = f * 1.9;
    float sway = (0.22 + 0.2 * LEVEL) * sin(x * 2.7 + TIME * 0.8 + phase) + 0.1 * FOLD * sin(x * 6.0 - TIME * 0.6 + phase * 2.3);
    float middle = span * (sway + (f - 0.5 * (RIBBONS - 1.0)) * 0.09);
    float angle = x * TURNS * 2.4 + TIME * 0.7 + phase;
    float width = max(abs(cos(angle)) * 0.3 * THICKNESS * span, 0.008);
    float row = clamp(floor(((p.y - middle) / width * 0.5 + 0.5) * rows), 0.0, rows - 1.0);
    float seed = hash(vec2(x / pitch + 200.5, row + f * 31.0));
    float side = (row + 0.5) / rows * 2.0 - 1.0;
    vec2 at = vec2(x + (seed - 0.5) * 0.3 * pitch, middle + side * width);
    float front = 0.5 + 0.5 * sin(angle + side * 0.9);
    float size = min(dot_size(DOTS * 0.0135 * (0.6 + 0.7 * seed) * mix(0.75, 1.15, front) * mix(1.7, 1.0, DETAIL)), 0.48 * pitch);
    float twinkle = 0.8 + 0.2 * sin(TIME * 2.0 + seed * TAU);
    float alpha = cover(length(p - at) - size) * mix(0.3, 1.0, front) * twinkle * smoothstep(0.0, 0.35, span);
    vec3 color = lift(ramp(f / max(RIBBONS, 2.0) + 0.28 * (x / R) + 0.18), 0.2);
    // 侧面最窄处粒子最密,偏亮。
    color = mix(color, vec3(1.0), 0.5 * front * (1.0 - smoothstep(0.03, 0.14, width)));
    sum = over(paint(color, alpha), sum);
  }
  return sum;
}
