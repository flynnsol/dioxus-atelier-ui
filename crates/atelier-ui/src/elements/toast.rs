use dioxus::prelude::*;

use super::AlertTone;

/// One notification for a [`ToastRegion`], such as `Toast::new("Saved").body("Your draft is safe.")`.
#[derive(Clone, PartialEq)]
pub struct Toast {
    pub title: String,
    pub body: String,
    pub tone: AlertTone,
    /// A button label and what it does; pressing it also dismisses the toast.
    pub action: Option<(String, Callback<()>)>,
    /// How long it shows before it goes by itself; 0 keeps it until it is dismissed.
    pub duration_ms: u32,
}

impl Toast {
    pub fn new(title: impl Into<String>) -> Self {
        Toast { title: title.into(), body: String::new(), tone: AlertTone::Info, action: None, duration_ms: 5000 }
    }
    pub fn body(self, body: impl Into<String>) -> Self {
        Toast { body: body.into(), ..self }
    }
    pub fn tone(self, tone: AlertTone) -> Self {
        Toast { tone, ..self }
    }
    pub fn action(self, label: impl Into<String>, handler: Callback<()>) -> Self {
        Toast { action: Some((label.into(), handler)), ..self }
    }
    pub fn duration_ms(self, duration_ms: u32) -> Self {
        Toast { duration_ms, ..self }
    }
}

/// The pure queue behind a [`ToastRegion`]: toasts in arrival order, the first `cap` of them shown.
#[derive(Clone, PartialEq)]
pub struct ToastQueue {
    items: Vec<(u64, Toast, u32)>,
    next_id: u64,
    cap: usize,
    hovered: bool,
    focused: bool,
}

impl ToastQueue {
    /// An empty queue that shows at most `cap` toasts at once (a cap of 0 is treated as 1).
    pub fn new(cap: usize) -> Self {
        ToastQueue { items: Vec::new(), next_id: 0, cap: cap.max(1), hovered: false, focused: false }
    }
    /// Adds a toast at the end and returns its id; past the cap it waits until a shown one goes.
    pub fn push(&mut self, toast: Toast) -> u64 {
        self.next_id += 1;
        let left = toast.duration_ms;
        self.items.push((self.next_id, toast, left));
        self.next_id
    }
    pub fn dismiss(&mut self, id: u64) {
        self.items.retain(|(i, ..)| *i != id);
        // The dismiss and action buttons are what hold focus, and a browser may not send focusout when
        // a focused element is removed. Clear the flag; focusin sets it again if focus moves to another toast.
        self.focused = false;
    }
    /// The shown toasts with their ids, oldest first.
    pub fn visible(&self) -> impl Iterator<Item = (u64, &Toast)> {
        self.items.iter().take(self.cap).map(|(id, t, _)| (*id, t))
    }
    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    pub fn set_hovered(&mut self, hovered: bool) {
        self.hovered = hovered;
    }
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }
    /// Countdowns stop while the pointer is over the region or focus is inside it.
    pub fn is_paused(&self) -> bool {
        self.hovered || self.focused
    }
    /// Counts `elapsed_ms` off each shown, timed toast and drops the ones whose time is up. Waiting
    /// toasts keep their full time. Does nothing while paused.
    pub fn tick(&mut self, elapsed_ms: u32) {
        if self.is_paused() {
            return;
        }
        for (_, toast, left) in self.items.iter_mut().take(self.cap) {
            if toast.duration_ms > 0 {
                *left = left.saturating_sub(elapsed_ms);
            }
        }
        self.items.retain(|(_, toast, left)| toast.duration_ms == 0 || *left > 0);
    }
}

/// The handle from [`use_toasts`]: `push` a [`Toast`] and the nearest [`ToastRegion`] shows it.
#[derive(Clone, Copy, PartialEq)]
pub struct Toasts(Signal<ToastQueue>);

impl Toasts {
    pub fn push(mut self, toast: Toast) -> u64 {
        self.0.write().push(toast)
    }
    pub fn dismiss(mut self, id: u64) {
        self.0.write().dismiss(id);
    }
}

/// The toast handle of the enclosing [`ToastRegion`]. Panics outside one.
pub fn use_toasts() -> Toasts {
    use_context::<Toasts>()
}

const TICK_MS: u32 = 250;
/// Sends a beat every `TICK_MS` for as long as the region is mounted.
const TICK_SCRIPT: &str = "while (true) { await new Promise((r) => setTimeout(r, 250)); dioxus.send(true); }";

/// A polite live region that shows the toasts its children push, such as
/// `ToastRegion { label: "Notifications", App {} }` with `use_toasts().push(Toast::new("Saved"))` inside.
///
/// The region (`role="region"`, `aria-live="polite"`, named by `label`) sits fixed in the bottom corner and
/// shows at most `max_visible` toasts (3 by default); the rest wait their turn. Each toast goes after its
/// `duration_ms` unless the pointer is over the region or focus is inside it, which pauses every countdown.
/// The dismiss and action buttons are native buttons with 44px targets. The tone shows as an icon as well as
/// colour; colours come from tokens, so it follows the light and dark themes, and it slides in only when
/// motion is allowed.
#[component]
pub fn ToastRegion(
    #[props(default = "Notifications".to_string(), into)] label: String,
    #[props(default = 3)] max_visible: usize,
    #[props(default = "Dismiss".to_string(), into)] dismiss_label: String,
    children: Element,
) -> Element {
    let mut queue = use_signal(|| ToastQueue::new(max_visible));
    use_context_provider(|| Toasts(queue));
    use_effect(move || {
        spawn(async move {
            let mut beat = document::eval(TICK_SCRIPT);
            while beat.recv::<bool>().await.is_ok() {
                if !queue.peek().is_empty() {
                    queue.write().tick(TICK_MS);
                }
            }
        });
    });
    let shown: Vec<(u64, Toast)> = queue.read().visible().map(|(id, t)| (id, t.clone())).collect();
    rsx! {
        {children}
        div {
            class: "toast-region",
            role: "region",
            aria_live: "polite",
            aria_label: "{label}",
            onmouseenter: move |_| queue.write().set_hovered(true),
            onmouseleave: move |_| queue.write().set_hovered(false),
            onfocusin: move |_| queue.write().set_focused(true),
            onfocusout: move |_| queue.write().set_focused(false),
            for (id, toast) in shown {
                div { key: "{id}", class: "toast {toast_tone(toast.tone)}",
                    span { class: "toast-icon", aria_hidden: "true", {toast_icon(toast.tone)} }
                    div { class: "toast-text",
                        p { class: "toast-title", "{toast.title}" }
                        if !toast.body.is_empty() {
                            p { class: "toast-body", "{toast.body}" }
                        }
                    }
                    if let Some((action, handler)) = toast.action.clone() {
                        button {
                            class: "toast-action",
                            r#type: "button",
                            onclick: move |_| {
                                handler.call(());
                                queue.write().dismiss(id);
                            },
                            "{action}"
                        }
                    }
                    button {
                        class: "toast-dismiss",
                        r#type: "button",
                        aria_label: "{dismiss_label} {toast.title}",
                        onclick: move |_| queue.write().dismiss(id),
                        span { aria_hidden: "true", "×" }
                    }
                }
            }
        }
    }
}

fn toast_tone(tone: AlertTone) -> &'static str {
    match tone {
        AlertTone::Info => "toast--info",
        AlertTone::Success => "toast--success",
        AlertTone::Warning => "toast--warning",
        AlertTone::Danger => "toast--danger",
    }
}

fn toast_icon(tone: AlertTone) -> &'static str {
    match tone {
        AlertTone::Info => "i",
        AlertTone::Success => "✓",
        AlertTone::Warning | AlertTone::Danger => "!",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    fn rule(selector: &str) -> &'static str {
        let at = COMPONENTS_SRC.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("no {selector} rule"));
        &COMPONENTS_SRC[at..at + COMPONENTS_SRC[at..].find('}').unwrap()]
    }

    fn titles(q: &ToastQueue) -> Vec<String> {
        q.visible().map(|(_, t)| t.title.clone()).collect()
    }

    #[test]
    fn the_queue_shows_the_oldest_up_to_its_cap_and_the_rest_wait() {
        let mut q = ToastQueue::new(2);
        let a = q.push(Toast::new("A"));
        q.push(Toast::new("B"));
        q.push(Toast::new("C"));
        assert_eq!((titles(&q), q.len()), (vec!["A".to_string(), "B".to_string()], 3));
        q.dismiss(a);
        assert_eq!(titles(&q), ["B", "C"]);
        assert_eq!(ToastQueue::new(0).cap, 1);
    }

    #[test]
    fn ticks_dismiss_shown_toasts_when_their_time_is_up_but_not_waiting_or_sticky_ones() {
        let mut q = ToastQueue::new(2);
        q.push(Toast::new("A").duration_ms(500));
        q.push(Toast::new("Sticky").duration_ms(0));
        q.push(Toast::new("C").duration_ms(500));
        q.tick(250);
        assert_eq!(titles(&q), ["A", "Sticky"]);
        q.tick(250);
        assert_eq!(titles(&q), ["Sticky", "C"]);
        q.tick(250);
        assert_eq!(titles(&q), ["Sticky", "C"], "C had its full time when it was shown");
        q.tick(250);
        assert_eq!(titles(&q), ["Sticky"]);
    }

    #[test]
    fn dismissing_the_focused_toast_does_not_leave_the_region_paused() {
        // The browser may never send focusout for a button that was removed while it held focus.
        let mut q = ToastQueue::new(3);
        let a = q.push(Toast::new("A").duration_ms(250));
        q.push(Toast::new("B").duration_ms(250));
        q.set_focused(true);
        q.dismiss(a);
        assert!(!q.is_paused(), "focus left with the dismissed toast");
        q.tick(250);
        assert!(q.is_empty(), "the remaining toast still expires");
    }

    #[test]
    fn hover_or_focus_pauses_every_countdown() {
        let mut q = ToastQueue::new(3);
        q.push(Toast::new("A").duration_ms(250));
        q.set_hovered(true);
        q.tick(1000);
        q.set_hovered(false);
        q.set_focused(true);
        q.tick(1000);
        assert!(q.is_paused() && q.len() == 1);
        q.set_focused(false);
        q.tick(250);
        assert!(q.is_empty());
    }

    #[test]
    fn the_region_is_a_named_polite_live_region_even_when_empty() {
        fn app() -> Element {
            rsx! { ToastRegion { label: "Alerts", p { "page" } } }
        }
        assert_eq!(
            render(app),
            r#"<p>page</p><div class="toast-region" role="region" aria-live="polite" aria-label="Alerts"></div>"#
        );
    }

    #[test]
    fn a_pushed_toast_shows_its_tone_text_action_and_a_named_dismiss_button() {
        #[component]
        fn Pusher() -> Element {
            let toasts = use_toasts();
            use_hook(move || {
                toasts.push(Toast::new("Saved").body("Draft kept.").tone(AlertTone::Success).action("Undo", Callback::new(|_| {})));
            });
            rsx! {}
        }
        fn app() -> Element {
            rsx! { ToastRegion { Pusher {} } }
        }
        let mut vdom = VirtualDom::new(app);
        vdom.rebuild_in_place();
        vdom.render_immediate(&mut dioxus::dioxus_core::NoOpMutations);
        let html = dioxus_ssr::render(&vdom);
        assert!(html.contains(r#"aria-label="Notifications""#), "{html}");
        assert!(html.contains(r#"<div class="toast toast--success"><span class="toast-icon" aria-hidden="true">✓</span>"#), "{html}");
        assert!(html.contains(r#"<p class="toast-title">Saved</p><p class="toast-body">Draft kept.</p>"#), "{html}");
        assert!(html.contains(r#"<button class="toast-action" type="button">Undo</button>"#), "{html}");
        assert!(html.contains(r#"<button class="toast-dismiss" type="button" aria-label="Dismiss Saved">"#), "{html}");
    }

    #[test]
    fn it_is_drawn_from_tokens_with_44px_targets_and_focus_rings() {
        for sel in [".toast-region", ".toast", ".toast-action", ".toast-dismiss"] {
            assert!(!rule(sel).contains('#'), "{sel} uses a literal colour");
        }
        assert!(rule(".toast").contains("var(--color-surface)"));
        for sel in [".toast-action", ".toast-dismiss"] {
            assert!(rule(sel).contains("min-height: 44px") && rule(sel).contains("min-width: 44px"), "{sel}");
        }
        assert!(rule(".toast-action:focus-visible, .toast-dismiss:focus-visible").contains("outline: 2px solid var(--color-accent-text)"));
    }

    #[test]
    fn it_slides_in_only_when_motion_is_allowed() {
        assert!(rule(".toast").contains("animation: toast-in"));
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .any(|b| b.contains(".toast { animation: none; }"));
        assert!(reduced, "a reduced-motion rule for toasts");
    }
}
