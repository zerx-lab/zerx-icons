use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

use crate::MonoIcon;

/// 按路径提供选中的图标,其余路径交给 `fallback`。
///
/// gpui-kit 的 `Icon` 和 gpui 的 `svg().path()` 只认路径,用到的图标要在这里列出;[`ZerxIcon`](crate::ZerxIcon) 不需要。
#[derive(Clone, Copy, Debug)]
pub struct ZerxAssets<F = ()> {
    icons: &'static [MonoIcon],
    fallback: F,
}

impl ZerxAssets {
    pub const fn new(icons: &'static [MonoIcon]) -> Self {
        Self { icons, fallback: () }
    }

    /// 应用原有的资源源,如 `gpui_kit::assets::Assets`。
    pub fn fallback<F: AssetSource>(self, fallback: F) -> ZerxAssets<F> {
        ZerxAssets { icons: self.icons, fallback }
    }
}

impl<F: AssetSource> AssetSource for ZerxAssets<F> {
    // gpui 按路径与尺寸缓存结果,只在第一次绘制时查找。
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match self.icons.iter().find(|icon| icon.path == path) {
            Some(icon) => Ok(Some(Cow::Borrowed(icon.svg.as_bytes()))),
            None => self.fallback.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = self.fallback.list(path)?;
        paths.extend(self.icons.iter().filter(|icon| icon.path.starts_with(path)).map(|icon| SharedString::new_static(icon.path)));
        Ok(paths)
    }
}
