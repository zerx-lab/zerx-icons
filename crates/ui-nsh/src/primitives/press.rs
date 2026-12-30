//! 按下时底面每边向内收 1px,内容不动。指针和键盘触发的反馈相同。

use nsh_core::prelude::*;
use nsh_core::{LayoutCurve, LayoutTransition};

use crate::theme::reduced_motion;
use crate::tokens;

#[derive(Clone, Copy)]
pub struct Press {
    pressed: Signal<bool>,
    surface: ElementRef,
}

pub fn press() -> Press {
    Press {
        pressed: signal(false),
        surface: element_ref(),
    }
}

impl Press {
    pub fn pressed(self) -> bool {
        self.pressed.get()
    }

    /// 挂到可按的根元素上,Enter 和 Space 都有反馈。点击本身仍由它自己的
    /// `on_press` 处理;这里占用它的按下、按键和失焦监听。
    pub fn attach<V: Interactive>(self, view: V) -> V {
        self.wire(view, true)
    }

    /// 链接用:Space 不触发链接,所以只有 Enter 有反馈。
    pub fn attach_link<V: Interactive>(self, view: V) -> V {
        self.wire(view, false)
    }

    /// 铺在根元素里、内容之下的底面;背景色和圆角由调用方加。
    pub fn surface(self) -> View {
        view()
            .element_ref(&self.surface)
            .absolute()
            .inset(move || -> Length { px(if self.pressed.get() { 1.0 } else { 0.0 }).into() })
            .pointer_events(PointerEvents::None)
    }

    fn wire<V: Interactive>(self, view: V, space: bool) -> V {
        let activates = move |event: &KeyEvent| {
            let key: &str = &event.key;
            key == "Enter" || (space && key == " ")
        };
        view.on_press_down(move |_: &PressEvent| self.pressed.set(true))
            .on_press_up(move |_: &PressEvent| self.release())
            .on_key_down(move |event: &KeyEvent| {
                if !event.repeat && activates(event) {
                    self.pressed.set(true);
                }
            })
            .on_key_up(move |event: &KeyEvent| {
                if activates(event) {
                    self.release();
                }
            })
            // 按住键时移走焦点收不到 key up
            .on_blur(move |_: &()| self.release())
    }

    /// 进入按下态。内建组件(`nsh_base::button` 等)只给按下、抬起事件、挂不了按键监听时,
    /// 在它的事件里调用这个和 [`Self::release`],代替 [`Self::attach`]。
    pub fn down(self) {
        self.pressed.set(true);
    }

    /// 结束按下态。控件在按住期间被禁用时收不到抬起事件,由它自己调用。
    pub fn release(self) {
        if !self.pressed.get_untracked() {
            return;
        }
        if !reduced_motion()
            && let tokens::Curve::Bezier(points) = tokens::Timing::PRESS_RELEASE.curve
        {
            let ms = tokens::Timing::PRESS_RELEASE.duration.as_secs_f32() * 1000.0;
            self.surface
                .animate_layout(LayoutTransition::new(LayoutCurve::Bezier(points), ms));
        }
        self.pressed.set(false);
    }
}
