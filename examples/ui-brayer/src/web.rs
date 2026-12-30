//! 页面到应用的消息通道。页面把收到的 `zerx:config` 原样交给 [`configure`],应用在下一帧应用,
//! 不重启。

use std::cell::RefCell;

use brayer::window::Wake;
use serde_json::Value;
use wasm_bindgen::prelude::*;

thread_local! {
	static INBOX: RefCell<Vec<Value>> = const { RefCell::new(Vec::new()) };
	static WAKE: RefCell<Wake> = RefCell::new(Wake::Noop);
}

/// 页面调用:`message` 是 `{ "config"?: …, "props"?: … }` 的 JSON。应用还没启动完时先排队。
///
/// # Errors
/// `message` 不是 JSON。
#[wasm_bindgen]
pub fn configure(message: &str) -> Result<(), JsError> {
	let message = serde_json::from_str(message).map_err(|err| JsError::new(&err.to_string()))?;
	INBOX.with_borrow_mut(|inbox| inbox.push(message));
	WAKE.with_borrow(Wake::wake);
	Ok(())
}

pub(crate) fn set_wake(wake: Wake) {
	wake.wake();
	WAKE.set(wake);
}

pub(crate) fn take() -> Vec<Value> {
	INBOX.take()
}
