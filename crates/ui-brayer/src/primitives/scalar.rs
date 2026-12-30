//! 单个数值用弹簧逼近目标,中途改目标时位置和速度都连续。
//!
//! 给需要逐帧算值的组件用(Table of Contents 的标记);能写成 CSS 过渡的用别的原语。
//! 时间是 `Document::now`,毫秒。

use brayer::kit::motion::fling::SpringParams;

use super::{Tier, layout::spring_params};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Scalar {
	to:     f64,
	/// 出发时离终点的距离、速度与时刻。
	x0:     f64,
	v0:     f64,
	start:  f64,
	spring: SpringParams,
}

impl Scalar {
	pub(crate) fn new(value: f64, tier: Tier) -> Self {
		Self { to: value, x0: 0.0, v0: 0.0, start: 0.0, spring: spring_params(tier.spring()) }
	}

	pub(crate) const fn target(&self) -> f64 {
		self.to
	}

	fn eval(&self, now: f64) -> (f64, f64) {
		self.spring.eval(self.x0, self.v0, (now - self.start).max(0.0) / 1000.0)
	}

	/// 此刻的值;停稳后就是目标值。
	pub(crate) fn value(&self, now: f64) -> f64 {
		if self.settled(now) { self.to } else { self.to + self.eval(now).0 }
	}

	pub(crate) fn settled(&self, now: f64) -> bool {
		let (x, v) = self.eval(now);
		x.abs() < 0.01 && v.abs() < 0.1
	}

	/// 从当前值和速度改奔向 `to`。
	pub(crate) fn retarget(&mut self, now: f64, to: f64) {
		let (x, v) = self.eval(now);
		self.x0 = self.to + x - to;
		self.v0 = v;
		self.to = to;
		self.start = now;
	}

	/// 直接到位。
	pub(crate) fn snap(&mut self, value: f64) {
		self.to = value;
		self.x0 = 0.0;
		self.v0 = 0.0;
	}
}
