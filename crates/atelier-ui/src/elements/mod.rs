//! Core elements: the everyday building blocks, driven by tokens.

mod badge;
mod button;
mod card;
mod checkbox;
mod field;
mod footer;
mod hero;
mod input;
mod nav;
mod section;
mod select;
mod spinner;
mod textarea;
mod kbd;
mod aspect_ratio;
mod separator;
mod skeleton;
mod switch;
mod radio_group;
mod progress;
mod empty_state;
mod alert;
mod breadcrumb;
mod avatar;
mod slider;
mod toggle;
mod native_select;
mod button_group;
mod input_group;
mod pagination;
mod scroll_area;
mod table;
mod otp_input;
mod tooltip;
mod code_block;
mod message;
mod prompt_input;
mod suggestion;
mod reasoning;

pub use badge::{Badge, BadgeFill, BadgeSize, BadgeTone};
pub use button::{Button, ButtonSize, ButtonVariant};
pub use card::Card;
pub use checkbox::Checkbox;
pub use field::{Field, FieldControl};
pub use footer::Footer;
pub use hero::{Hero, HeroAlign, HeroBackground, HeroSize, HeroVariant, HeroWidth};
pub use input::{Input, InputType};
pub use nav::Nav;
pub use section::{Section, SectionTone};
pub use select::{Select, SelectOption};
pub use spinner::Spinner;
pub use textarea::Textarea;
pub use kbd::Kbd;
pub use aspect_ratio::AspectRatio;
pub use separator::{Separator, SeparatorOrientation};
pub use skeleton::{Skeleton, SkeletonShape};
pub use switch::Switch;
pub use radio_group::RadioGroup;
pub use progress::Progress;
pub use empty_state::EmptyState;
pub use alert::{Alert, AlertTone};
pub use breadcrumb::{Breadcrumb, BreadcrumbItem};
pub use avatar::{Avatar, AvatarGroup, AvatarPerson, AvatarSize};
pub use slider::Slider;
pub use toggle::{Toggle, ToggleGroup};
pub use native_select::NativeSelect;
pub use button_group::{ButtonGroup, ButtonGroupOrientation};
pub use input_group::InputGroup;
pub use pagination::{pagination_items, PageItem, Pagination};
pub use scroll_area::{ScrollArea, ScrollAreaOrientation};
pub use table::{Table, TableAlign, TableColumn, TableRow, TableRowState};
pub use otp_input::{otp_backspace, otp_move, otp_type, OtpInput};
pub use tooltip::{Tooltip, TooltipPlacement};
pub use code_block::CodeBlock;
pub use message::{Bubble, Message, MessageRole};
pub use prompt_input::{prompt_can_send, prompt_rows, prompt_sends_on, PromptInput};
pub use suggestion::{Suggestion, Suggestions};
pub use reasoning::Reasoning;

#[cfg(test)]
pub(crate) fn render(app: fn() -> dioxus::prelude::Element) -> String {
    let mut vdom = dioxus::prelude::VirtualDom::new(app);
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}
