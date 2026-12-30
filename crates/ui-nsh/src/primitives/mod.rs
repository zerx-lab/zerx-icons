//! 组件的动效只能来自这里的原语,见 docs/component-design.md。

mod collapse;
mod drag;
mod group;
mod highlight;
mod indicator;
mod layout;
mod merge;
mod motion;
mod presence;
mod press;
mod reveal;
mod roving;
mod scrub;
mod shimmer;
mod spinner;
mod swap;

pub use collapse::{collapse, collapse_kept};
pub use drag::{
    Drag, DragApi, DragAxis, DragBounds, DragMove, DragOffset, DragRange, DragSnap, SpringSpeed, drag,
};
pub(crate) use group::Follower;
pub use group::{Group, Item, Rect, group};
pub use highlight::{Highlight, highlight};
pub use indicator::{Indicator, IndicatorShape, indicator};
pub use layout::{Layout, LayoutApi, LayoutItem, layout, reorder_index};
pub use merge::{Merge, merge};
pub(crate) use motion::{leave, recoil, timed};
pub use motion::{Tier, color_transition, fade, travel};
pub use presence::{
    Layers, PopupPresence, PresenceMotion, presence, presence_into, presence_layers, presence_popup,
};
pub use press::{Press, press};
pub use reveal::reveal;
pub use roving::{Roving, roving};
pub use scrub::{Scrub, ScrubPhase, scrub};
pub use shimmer::shimmer;
pub use spinner::spinner;
pub use swap::swap;
