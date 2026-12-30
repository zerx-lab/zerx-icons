//! 示例附件,各目标用同一套:一张 64×64 的 PNG 照片和一份 PDF。

use zerx_ui_gpui::Attachment;

pub fn photo() -> Attachment {
    Attachment::new(
        "mountains.png",
        "image/png",
        include_bytes!("../../assets/mountains.png").to_vec(),
    )
}

pub fn brief() -> Attachment {
    Attachment::new(
        "project-brief.pdf",
        "application/pdf",
        b"%PDF-1.4\n%%EOF\n".to_vec(),
    )
}
