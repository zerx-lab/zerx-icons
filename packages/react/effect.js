"use client";
import { effectAttributes, effectStyle, mountEffect } from "@zerx-icons/core/effect";
import { createElement, forwardRef, useEffect, useImperativeHandle, useRef } from "react";

export function defineEffect(name, effect) {
  const Component = forwardRef(function Effect({ size, label, colors, level, speed, paused, idle, activation, settle, sound, params, style, ...rest }, ref) {
    const options = { colors, level, speed, paused, idle, activation, settle, sound, params };
    const canvas = useRef(null);
    const mounted = useRef(null);
    useImperativeHandle(ref, () => canvas.current, []);
    useEffect(() => {
      mounted.current = mountEffect(canvas.current, effect, options);
      return () => mounted.current.destroy();
    }, []);
    // 颜色数组与参数对象常在渲染时新建,按内容比较。
    useEffect(() => mounted.current.update(options), [colors?.join(), level, speed, paused, idle, activation, settle, sound, JSON.stringify(params)]);
    return createElement("canvas", { ...effectAttributes({ label }), ...rest, ref: canvas, style: { ...effectStyle({ size }), ...style } });
  });
  Component.displayName = name;
  return Component;
}
