// 薄膜干涉:膜厚随流动变化,色带绕着边缘打转;正对视线的中间透明。
vec4 effect(vec2 p) {
  float a = atan(p.y, p.x);
  float swell = sin(a * 2.0 + TIME * 1.3) * 0.6 + sin(a * 3.0 - TIME * 1.7 + 1.0) * 0.4;
  float radius = R * (0.975 + WOBBLE * (0.008 + 0.03 * LEVEL) * swell);
  vec2 q = p / radius;
  float k = min(length(q), 1.0);
  float z = sqrt(1.0 - k * k);

  vec2 s = turn(q, 0.5 * sin(TIME * 0.4) + SWIRL * k);
  float film = noise(s * 1.7 + vec2(TIME * 0.25, -TIME * 0.18)) + 0.5 * noise(s * 3.4 - vec2(TIME * 0.2, 4.0));
  float thickness = film * 0.9 + 0.55 * (1.0 - z) + 0.22 * q.y;
  vec3 band = palette(thickness * FILM - TIME * 0.06);
  band = mix(band, vec3(1.0), 0.12 + 0.4 * square(sin(thickness * 7.0)));

  float edge = 0.05 + 0.5 * smoothstep(0.35, 0.95, film * 0.8) * k * k + 0.75 * pow(k, 5.0);
  vec4 skin = paint(band, edge);
  float line = exp(-square((k - 0.97) / max(0.022, PX)));
  skin = over(paint(mix(band, vec3(1.0), 0.3), line * 0.85), skin);

  // 窗户的倒影:左上一弯,右下是它在背面的倒像。
  float b = atan(q.y, q.x);
  float upper = exp(-square((k - 0.8) / 0.055)) * (1.0 - smoothstep(0.28, 0.5, abs(b + 2.25)));
  float lower = exp(-square((k - 0.78) / 0.035)) * (1.0 - smoothstep(0.16, 0.34, abs(b - 0.85)));
  skin = over(paint(vec3(1.0), upper * 0.95 + lower * 0.6), skin);
  return skin * cover(length(p) - radius);
}
