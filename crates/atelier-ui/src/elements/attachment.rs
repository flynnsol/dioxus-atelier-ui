use dioxus::prelude::*;

/// What kind of file an [`Attachment`] is. Shown in words beside the size, never by the icon alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentKind {
    #[default]
    File,
    Image,
    Document,
    Audio,
    Video,
    Archive,
}

impl AttachmentKind {
    /// Guesses the kind from the file name extension; unknown or missing extensions are a plain file.
    pub fn from_name(name: &str) -> Self {
        match extension(name).to_ascii_lowercase().as_str() {
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "avif" | "svg" | "heic" | "bmp" => Self::Image,
            "pdf" | "doc" | "docx" | "odt" | "rtf" | "txt" | "md" | "xls" | "xlsx" | "csv" | "ppt" | "pptx" => Self::Document,
            "mp3" | "wav" | "ogg" | "flac" | "m4a" | "aac" => Self::Audio,
            "mp4" | "mov" | "webm" | "mkv" | "avi" => Self::Video,
            "zip" | "gz" | "tgz" | "tar" | "7z" | "rar" | "bz2" | "xz" => Self::Archive,
            _ => Self::File,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::File => "File",
            Self::Image => "Image",
            Self::Document => "Document",
            Self::Audio => "Audio",
            Self::Video => "Video",
            Self::Archive => "Archive",
        }
    }

    /// The short text for the icon, at most four letters so it fits its box: FILE, IMG, DOC, AUD, VID, ZIP.
    pub fn abbreviation(self) -> &'static str {
        match self {
            Self::File => "FILE",
            Self::Image => "IMG",
            Self::Document => "DOC",
            Self::Audio => "AUD",
            Self::Video => "VID",
            Self::Archive => "ZIP",
        }
    }
}

/// The icon text: the extension in capitals, cut to four characters, or the kind's abbreviation without one.
fn icon_text(name: &str, kind: AttachmentKind) -> String {
    match extension(name) {
        "" => kind.abbreviation().to_string(),
        ext => ext.chars().take(4).collect::<String>().to_uppercase(),
    }
}

/// The text after the last dot, or "" when there is none (a leading dot alone, as in ".env", does not count).
fn extension(name: &str) -> &str {
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => ext,
        _ => "",
    }
}

/// A byte count for people: "512 B", "1.2 KB", "3 MB". Steps of 1024, one decimal, no trailing ".0".
pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 7] = ["B", "KB", "MB", "GB", "TB", "PB", "EB"];
    let (mut value, mut unit) = (bytes as f64, 0);
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    let mut rounded = (value * 10.0).round() / 10.0;
    if rounded >= 1024.0 && unit < UNITS.len() - 1 {
        rounded /= 1024.0;
        unit += 1;
    }
    if rounded.fract() == 0.0 { format!("{rounded:.0} {}", UNITS[unit]) } else { format!("{rounded:.1} {}", UNITS[unit]) }
}

/// Marks the chips inside [`Attachments`] as list items.
#[derive(Clone, Copy)]
struct InAttachments;

/// One attached file as a chip: a type icon (or an image `preview`), the name, the kind and the
/// formatted `size`. Pass `onremove` for a remove button: a native `<button>`, so Enter and Space press
/// it, named "Remove {name}" and at least 44px square. Inside [`Attachments`] it is a list item.
#[component]
pub fn Attachment(
    #[props(into)] name: String,
    size: Option<u64>,
    kind: Option<AttachmentKind>,
    #[props(into)] preview: Option<String>,
    onremove: Option<EventHandler<()>>,
) -> Element {
    let kind = kind.unwrap_or_else(|| AttachmentKind::from_name(&name));
    let class = if kind == AttachmentKind::Image { "attachment attachment--image" } else { "attachment" };
    let role = try_use_context::<InAttachments>().map(|_| "listitem");
    let icon = icon_text(&name, kind);
    let meta = match size {
        Some(bytes) => format!("{}, {}", kind.label(), format_size(bytes)),
        None => kind.label().to_string(),
    };
    rsx! {
        div { class, role,
            if let Some(src) = preview {
                img { class: "attachment-preview", src, alt: "", loading: "lazy" }
            } else {
                span { class: "attachment-icon", aria_hidden: "true", "{icon}" }
            }
            span { class: "attachment-text",
                span { class: "attachment-name", title: "{name}", "{name}" }
                span { class: "attachment-meta", "{meta}" }
            }
            if let Some(onremove) = onremove {
                button {
                    class: "attachment-remove",
                    r#type: "button",
                    aria_label: "Remove {name}",
                    onclick: move |_| onremove.call(()),
                    span { aria_hidden: "true", "×" }
                }
            }
        }
    }
}

/// A named list of [`Attachment`] chips that wraps onto new lines.
#[component]
pub fn Attachments(#[props(default = "Attachments".to_string(), into)] label: String, children: Element) -> Element {
    use_context_provider(|| InAttachments);
    rsx! {
        div { class: "attachments", role: "list", aria_label: "{label}", {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    #[test]
    fn sizes_read_in_bytes_kilobytes_megabytes_and_gigabytes() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(1023), "1023 B");
        assert_eq!(format_size(1024), "1 KB");
        assert_eq!(format_size(1536), "1.5 KB");
        assert_eq!(format_size(1_258_291), "1.2 MB");
        assert_eq!(format_size(1024 * 1024 - 1), "1 MB");
        assert_eq!(format_size(3 * 1024 * 1024 * 1024), "3 GB");
        assert_eq!(format_size(u64::MAX), "16 EB");
    }

    #[test]
    fn the_kind_comes_from_the_extension_in_any_case() {
        assert_eq!(AttachmentKind::from_name("photo.JPG"), AttachmentKind::Image);
        assert_eq!(AttachmentKind::from_name("brief.pdf"), AttachmentKind::Document);
        assert_eq!(AttachmentKind::from_name("song.mp3"), AttachmentKind::Audio);
        assert_eq!(AttachmentKind::from_name("clip.mp4"), AttachmentKind::Video);
        assert_eq!(AttachmentKind::from_name("site.tar.gz"), AttachmentKind::Archive);
        assert_eq!(AttachmentKind::from_name("Makefile"), AttachmentKind::File);
        assert_eq!(AttachmentKind::from_name(".env"), AttachmentKind::File);
        assert_eq!(AttachmentKind::Document.label(), "Document");
    }

    #[test]
    fn a_file_chip_shows_an_icon_its_name_kind_and_size_and_a_named_remove_button() {
        fn app() -> Element {
            rsx! { Attachment { name: "brief.pdf", size: 1_258_291, onremove: |_| {} } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="attachment">"#), "{html}");
        assert!(html.contains(r#"<span class="attachment-icon" aria-hidden="true">PDF</span>"#), "{html}");
        assert!(html.contains(r#"<span class="attachment-name" title="brief.pdf">brief.pdf</span>"#), "{html}");
        assert!(html.contains(r#"<span class="attachment-meta">Document, 1.2 MB</span>"#), "{html}");
        assert!(html.contains(r#"<button class="attachment-remove" type="button" aria-label="Remove brief.pdf">"#), "{html}");
        assert!(!html.contains("role="), "a lone chip is not a list item: {html}");
    }

    #[test]
    fn an_image_chip_puts_its_preview_only_in_an_img_src_and_no_button_without_onremove() {
        fn app() -> Element {
            rsx! { Attachment { name: "cat.png", kind: AttachmentKind::Image, preview: "/cat.png?a=1&b=\"x\"" } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="attachment attachment--image">"#), "{html}");
        assert!(html.contains(r#"<img class="attachment-preview" src="/cat.png?a=1&#38;b=&#34;x&#34;" alt="""#), "{html}");
        assert_eq!(html.matches("cat.png?").count(), 1, "{html}");
        assert!(!html.contains("style=") && !html.contains("<button"), "{html}");
        assert!(html.contains(r#"<span class="attachment-meta">Image</span>"#), "{html}");
    }

    #[test]
    fn the_icon_text_is_at_most_four_characters_for_every_kind_and_any_name() {
        use AttachmentKind::*;
        for kind in [File, Image, Document, Audio, Video, Archive] {
            for name in ["readme", ".env", "a.b", "brief.pdf", "budget.xlsx", "app.webmanifest", "ü.ñññññ"] {
                let icon = icon_text(&name, kind);
                assert!(!icon.is_empty() && icon.chars().count() <= 4, "{name:?} as {kind:?} shows {icon:?}");
            }
            assert!(kind.abbreviation().chars().count() <= 4, "{kind:?}");
        }
        assert_eq!(icon_text("readme", Document), "DOC");
        assert_eq!(icon_text("Makefile", File), "FILE");
        assert_eq!(icon_text("brief.pdf", Document), "PDF");
        assert_eq!(icon_text("budget.xlsx", Document), "XLSX");
        assert_eq!(icon_text("app.webmanifest", File), "WEBM");
    }

    #[test]
    fn a_chip_without_an_extension_shows_a_short_aria_hidden_icon_and_names_its_kind_in_words() {
        fn app() -> Element {
            rsx! { Attachment { name: "readme", kind: AttachmentKind::Document } }
        }
        let html = render(app);
        assert!(html.contains(r#"<span class="attachment-icon" aria-hidden="true">DOC</span>"#), "{html}");
        assert!(!html.contains("DOCUMENT"), "{html}");
        // What a screen reader reads: everything but the aria-hidden icon, the name then the kind.
        let read = html.replace(r#"<span class="attachment-icon" aria-hidden="true">DOC</span>"#, "");
        let (name, kind) = (read.find(">readme</span>").expect("the name"), read.find(">Document</span>").expect("the kind"));
        assert!(name < kind, "{html}");
    }

    #[test]
    fn attachments_are_a_named_list_of_list_items() {
        fn app() -> Element {
            rsx! {
                Attachments { label: "Files to send",
                    Attachment { name: "a.txt" }
                    Attachment { name: "b.zip", size: 10 }
                }
            }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="attachments" role="list" aria-label="Files to send">"#), "{html}");
        assert_eq!(html.matches(r#"<div class="attachment" role="listitem">"#).count(), 2, "{html}");
    }

    #[test]
    fn chips_are_drawn_from_tokens_with_a_44px_remove_button_that_holds_still_for_reduced_motion() {
        let at = COMPONENTS_SRC.find("\n.attachment {").expect(".attachment rule");
        let chip = &COMPONENTS_SRC[at..at + COMPONENTS_SRC[at..].find('}').unwrap()];
        assert!(chip.contains("var(--color-border)") && chip.contains("var(--color-surface)") && !chip.contains('#'), "{chip}");
        let at = COMPONENTS_SRC.find("\n.attachment-remove {").expect(".attachment-remove rule");
        let remove = &COMPONENTS_SRC[at..at + COMPONENTS_SRC[at..].find('}').unwrap()];
        assert!(remove.contains("min-width: 44px") && remove.contains("min-height: 44px"), "{remove}");
        assert!(COMPONENTS_SRC.contains(".attachments {") && COMPONENTS_SRC.contains(".attachment-preview {"));
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .any(|b| b.contains(".attachment-remove { transition: none; }"));
        assert!(reduced, "a reduced-motion rule for the remove button");
    }
}
