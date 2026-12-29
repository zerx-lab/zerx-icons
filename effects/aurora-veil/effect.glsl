// 夜空里垂下几层极光:下缘清晰,向上散开;竖直的光柱沿着帷幕游走,星星只在暗处看得见。
vec4 effect(vec2 p) {
  vec2 q = p / R;
  float k = min(length(q), 1.0);
  float z = sqrt(1.0 - k * k);
  float t = TIME * 1.2;
  vec3 color = mix(C3 * 0.1, C1 * 0.22, smoothstep(-0.7, 1.0, q.y));
  float covered = 0.0;
  for (int i = 0; i < 5; i++) {
    float f = float(i);
    if (f >= CURTAINS) {
      break;
    }
    float place = (f + 0.5) / CURTAINS;
    float hang = mix(-0.12, 0.62, place) + SWING * (0.15 * sin(q.x * (2.1 + 0.5 * f) + t * 0.42 + f * 2.4) + 0.07 * sin(q.x * 5.3 - t * 0.6 + f));
    float up = hang - q.y;
    float slide = q.x * 9.0 + 2.5 * sin(q.x * 1.7 + t * 0.2 + f) + f * 13.0;
    float ray = mix(1.0, 0.2 + 1.1 * noise(vec2(slide, t * 0.5)), RAYS);
    float height = THICKNESS * (0.3 + 0.2 * LEVEL) * (0.6 + 0.8 * noise(vec2(slide * 0.4, t * 0.3 + 7.0)));
    float veil = smoothstep(-0.05, 0.03, up) * exp(-max(up, 0.0) / height) * ray;
    vec3 tint = lift(ramp(0.05 + 0.75 * saturate(up / (2.2 * height)) + 0.12 * f), 0.7);
    color = mix(color, tint, saturate(veil * 0.92));
    color = mix(color, vec3(1.0), 0.32 * saturate(ray) * exp(-square((up - 0.02) / 0.035)));
    covered = max(covered, veil);
  }
  vec2 sky = q * 9.0;
  float seed = hash(floor(sky) + 40.0);
  float star = (1.0 - smoothstep(0.0, 0.16, length(fract(sky) - 0.5))) * step(0.8, seed) * (0.6 + 0.4 * sin(TIME * 1.7 + seed * 60.0));
  color = mix(color, vec3(1.0), STARS * star * DETAIL * saturate(1.0 - 1.6 * covered));
  color *= 0.72 + 0.28 * z;
  color += lift(C2, 0.5) * (0.26 * pow(k, 8.0));
  return paint(min(color, vec3(1.0)), cover(length(p) - R));
}
