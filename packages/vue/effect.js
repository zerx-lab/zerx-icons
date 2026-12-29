import { effectAttributes, effectStyle, mountEffect } from "@zerx-icons/core/effect";
import { defineComponent, h, onBeforeUnmount, onMounted, ref, watch } from "vue";

export function defineEffect(name, effect) {
  return defineComponent({
    name,
    props: {
      size: [Number, String],
      label: String,
      colors: Array,
      level: Number,
      speed: Number,
      paused: Boolean,
      idle: Boolean,
      activation: Number,
      settle: Number,
      sound: Function,
      params: Object,
    },
    setup(props) {
      const canvas = ref(null);
      const options = () => ({
        colors: props.colors,
        level: props.level,
        speed: props.speed,
        paused: props.paused,
        idle: props.idle,
        activation: props.activation,
        settle: props.settle,
        sound: props.sound,
        // 展开一次,直接改响应式对象里的某一项也能察觉。
        params: { ...props.params },
      });
      let mounted;
      onMounted(() => {
        mounted = mountEffect(canvas.value, effect, options());
      });
      watch(options, (next) => mounted?.update(next));
      onBeforeUnmount(() => mounted.destroy());
      return () => h("canvas", { ...effectAttributes(props), ref: canvas, style: effectStyle(props) });
    },
  });
}
