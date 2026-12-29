// 全部特效共用的函数。只有被用到的才会进产物;写法限制见 docs/effects.md。
// 另有两个原语由各后端自带:hash(vec2) 整数格随机数、saturate(float)。

const float TAU = 6.2831853;
/** 主体半径:24 网格里的圆 Ø20,四周留给光晕。 */
const float R = 0.8333;

float wrap(float x, float n) {
  return x - n * floor(x / n);
}
float square(float x) {
  return x * x;
}
vec2 turn(vec2 p, float a) {
  float c = cos(a);
  float s = sin(a);
  return vec2(c * p.x - s * p.y, s * p.x + c * p.y);
}

/** 有向距离 → 抗锯齿的覆盖率。 */
float cover(float d) {
  return saturate(0.5 - d / PX);
}
/** 圆点不小于一个像素,小尺寸下才不闪。 */
float dot_size(float size) {
  return max(size, 0.85 * PX);
}

float noise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = p - i;
  vec2 u = f * f * (3.0 - 2.0 * f);
  float top = mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x);
  float bottom = mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x);
  return mix(top, bottom, u.y);
}
float noise3(vec3 p) {
  float slice = floor(p.z);
  float f = p.z - slice;
  vec2 shift = vec2(37.0, 17.0);
  return mix(noise(p.xy + shift * slice), noise(p.xy + shift * (slice + 1.0)), f * f * (3.0 - 2.0 * f));
}
/** 四层噪声叠加,多数落在 0.25..0.75。 */
float fbm(vec2 p) {
  vec2 q = p;
  float gain = 0.5333;
  float sum = 0.0;
  for (int i = 0; i < 4; i++) {
    sum += gain * noise(q);
    q = turn(q, 0.65) * 2.03;
    gain *= 0.5;
  }
  return sum;
}
/** 噪声的中线变成细脊,k 越大越细。 */
float ridge(float v, float k) {
  return pow(saturate(1.0 - abs(2.0 * v - 1.0)), k);
}

/** 三种颜色依次过渡。 */
vec3 ramp(float t) {
  return mix(mix(C1, C2, smoothstep(0.0, 0.5, t)), C3, smoothstep(0.5, 1.0, t));
}
/** 同上,首尾相接。 */
vec3 palette(float t) {
  float s = fract(t) * 3.0;
  vec3 c = mix(mix(C1, C2, smoothstep(0.0, 1.0, s)), C3, smoothstep(1.0, 2.0, s));
  return mix(c, C1, smoothstep(2.0, 3.0, s));
}

/** 黑色发不出光:颜色接近黑时提亮,材质才有明暗;其他颜色原样返回。 */
vec3 lift(vec3 color, float amount) {
  float peak = max(color.r, max(color.g, color.b));
  return mix(color, vec3(1.0), amount * (1.0 - smoothstep(0.1, 0.4, peak)));
}

/** 从暗部依次经过三种颜色。暗部是第一种颜色的 `dark` 倍,深色主题里球体才有重量。 */
vec3 depths(float t, float dark) {
  vec3 low = mix(C1 * dark, lift(C1, 0.3), smoothstep(0.0, 0.42, t));
  return mix(mix(low, lift(C2, 0.6), smoothstep(0.34, 0.72, t)), lift(C3, 0.9), smoothstep(0.66, 1.0, t));
}

/** 颜色一律预乘透明度。 */
vec4 paint(vec3 color, float alpha) {
  float a = saturate(alpha);
  return vec4(color * a, a);
}
vec4 over(vec4 top, vec4 under) {
  return top + under * (1.0 - top.a);
}

/** 玻璃球的反光:顶部一片柔光,左上一点亮斑。q 以球半径为 1。 */
float gloss(vec2 q) {
  vec2 sheet = (q - vec2(0.0, -0.56)) / vec2(0.66, 0.36);
  float soft = (1.0 - smoothstep(0.2, 1.0, length(sheet))) * smoothstep(-1.0, 0.7, -sheet.y);
  float spot = 1.0 - smoothstep(0.0, 1.0, length(turn(q - vec2(-0.42, -0.6), 0.62) / vec2(0.2, 0.09)));
  return 0.34 * soft + 0.85 * spot;
}
