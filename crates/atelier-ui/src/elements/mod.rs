//! Core elements: the everyday building blocks, driven by tokens.

mod alert;
mod alert_dialog;
mod aspect_ratio;
mod attachment;
mod avatar;
mod badge;
mod banner;
mod breadcrumb;
mod button;
mod button_group;
mod calendar;
mod card;
mod chain_of_thought;
mod chart;
mod checkbox;
mod citation;
mod clipboard;
mod code_block;
mod combobox;
mod command_palette;
mod confirmation;
mod context_menu;
mod copy_button;
mod data_table;
mod date_picker;
mod drawer;
mod dropdown_menu;
mod duration;
mod empty_state;
mod field;
mod flow_chart;
mod footer;
mod hero;
mod hero_layouts;
mod hover_card;
mod input;
mod input_group;
mod item;
mod kbd;
mod menubar;
mod message;
mod message_scroller;
mod nav;
mod navigation_menu;
mod otp_input;
mod pagination;
mod palette_picker;
mod plan;
mod popover;
mod progress;
mod prompt_input;
mod questionnaire;
mod radio_group;
mod reasoning;
mod resizable;
mod scroll_area;
mod section;
mod select;
mod separator;
mod sidebar;
mod skeleton;
mod slider;
mod spinner;
mod stack_trace;
mod streaming;
mod subagent_run;
mod suggestion;
mod switch;
mod table;
mod task;
mod terminal;
mod textarea;
mod theme_toggle;
mod toast;
mod toggle;
mod tool_call;
mod tooltip;
mod trace;

pub use alert::{Alert, AlertTone};
pub use alert_dialog::AlertDialog;
pub use aspect_ratio::AspectRatio;
pub use attachment::{format_size, Attachment, AttachmentKind, Attachments};
pub use avatar::{Avatar, AvatarGroup, AvatarPerson, AvatarSize};
pub use badge::{Badge, BadgeFill, BadgeSize, BadgeTone};
pub use banner::{Banner, BannerTone};
pub use breadcrumb::{Breadcrumb, BreadcrumbItem};
pub use button::{Button, ButtonSize, ButtonVariant};
pub use button_group::{ButtonGroup, ButtonGroupOrientation};
pub use calendar::{calendar_move, days_in_month, is_leap_year, month_grid, Calendar, CalendarLabels, CivilDate, Weekday};
pub use card::Card;
pub use chain_of_thought::{ChainOfThought, ChainOfThoughtIcon, ChainOfThoughtStep};
pub use chart::{area_path, bar_slots, chart_height, chart_step, format_value, label_every, line_path, marker_path, nice_ticks, point_label, scale, stack_values, AreaChart, BarChart, ChartFormat, ChartSeries, LineChart};
pub use checkbox::Checkbox;
pub use citation::{InlineCitation, Source, Sources};
pub use code_block::CodeBlock;
pub use combobox::Combobox;
pub use command_palette::{command_composing, command_key, command_results, command_score, command_status, CommandGroup, CommandItem, CommandKey, CommandPalette, CommandShortcut, COMMAND_PALETTE_MAX};
pub use confirmation::{Confirmation, ConfirmationDecision};
pub use context_menu::{context_menu_place, ContextMenu};
pub use copy_button::{copy_button_texts, CopyButton, COPY_FAILED};
pub use data_table::{id_part, next_sort, parse_number, select_all_state, select_rows, selection_count, sort_key, sort_rows, toggle_all, DataColumn, DataSort, DataTable, SelectAll, SortDirection, SortKey, SortKind};
pub use date_picker::{check_typed_date, DatePicker, DateProblem};
pub use drawer::{drag_distance, should_close, Drawer, DrawerSide, Sheet};
pub use dropdown_menu::{DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuGroup, DropdownMenuItem, DropdownMenuPlacement, DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuSub};
pub use empty_state::EmptyState;
pub use field::{Field, FieldControl};
pub use flow_chart::{band_path, flow_item_in, flow_layout, flow_lit, flow_step, flow_width, FlowBand, FlowChart, FlowItem, FlowLayout, FlowLink, FlowNode, FlowNodeBox, FLOW_GAP, FLOW_HEIGHT, FLOW_MIN_BAND, FLOW_MIN_NODE};
pub use footer::Footer;
pub use hero::{Hero, HeroAlign, HeroBackground, HeroImage, HeroMedia, HeroRatio, HeroSize, HeroVariant, HeroWidth};
pub use hero_layouts::{EmailCapture, HeroStat, HeroStats, LogoItem, LogoStrip};
pub use hover_card::{HoverCard, HoverCardPlacement};
pub use input::{Input, InputType};
pub use input_group::InputGroup;
pub use item::{Item, ItemGroup};
pub use kbd::Kbd;
pub use menubar::{menubar_chosen, menubar_key, menubar_shortcut_hint, menubar_step, Menubar, MenubarEvent, MenubarItem, MenubarItemKind, MenubarKey, MenubarMenu, MenubarState};
pub use message::{Bubble, Message, MessageRole};
pub use message_scroller::{is_at_bottom, scroller_jump_behavior, scroller_pinned, MessageScroller};
pub use nav::{Nav, NavVariant};
pub use navigation_menu::{NavigationItem, NavigationLinkCard, NavigationLinkCardStyle, NavigationMenu, NavigationMenuStyle, NavigationPanel, NavigationPanelLayout, NavigationTrigger};
pub use otp_input::{otp_backspace, otp_move, otp_type, OtpInput};
pub use pagination::{pagination_items, PageItem, Pagination};
pub use palette_picker::{palette_options, PalettePicker};
pub use plan::{Plan, PlanStep};
pub use popover::{popover_flip, Popover, PopoverPlacement, PopoverRect};
pub use progress::Progress;
pub use prompt_input::{prompt_can_send, prompt_rows, prompt_sends_on, PromptInput};
pub use questionnaire::{Answer, Question, QuestionKind, Questionnaire};
pub use radio_group::RadioGroup;
pub use reasoning::Reasoning;
pub use resizable::{resizable_bounds, resizable_drag, resizable_fit, resizable_key, resizable_move, ResizeKey, Resizable, ResizableOrientation, ResizablePanel, RESIZE_BIG_STEP, RESIZE_STEP};
pub use scroll_area::{ScrollArea, ScrollAreaOrientation};
pub use section::{Section, SectionTone};
pub use select::{Select, SelectOption};
pub use separator::{Separator, SeparatorOrientation};
pub use sidebar::{sidebar_key, sidebar_move, sidebar_step, sidebar_sticky_top, Sidebar, SidebarInput, SidebarItem, SidebarKey, SidebarSection};
pub use skeleton::{Skeleton, SkeletonShape};
pub use slider::Slider;
pub use spinner::Spinner;
pub use stack_trace::{is_own, parse_stack_trace, stack_trace_text, StackFrame, StackTrace};
pub use streaming::{Streaming, StreamingMarker};
pub use subagent_run::SubagentRun;
pub use suggestion::{Suggestion, Suggestions};
pub use switch::Switch;
pub use table::{Table, TableAlign, TableColumn, TableRow, TableRowState};
pub use task::{Queue, QueueItem, Task, TaskState};
pub use terminal::{parse_ansi, strip_ansi, terminal_push, terminal_text, AnsiColor, AnsiParser, AnsiSpan, AnsiStyle, Terminal, TerminalLine, TerminalLineKind};
pub use textarea::Textarea;
pub use theme_toggle::{theme_toggle_label, ThemeToggle};
pub use toast::{use_toasts, Toast, ToastQueue, ToastRegion, Toasts};
pub use toggle::{Toggle, ToggleGroup};
pub use tool_call::{ToolCall, ToolCallState};
pub use tooltip::{Tooltip, TooltipPlacement};
pub use trace::{trace_total, Trace, TraceSpan};

#[cfg(test)]
pub(crate) fn render(app: fn() -> dioxus::prelude::Element) -> String {
    let mut vdom = dioxus::prelude::VirtualDom::new(app);
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_mod_and_pub_use_lines_are_in_alphabetical_order() {
        let src = include_str!("mod.rs");
        for prefix in ["mod ", "pub use "] {
            let names: Vec<&str> = src.lines().filter_map(|l| l.strip_prefix(prefix)).filter(|n| *n != "tests {").collect();
            let mut sorted = names.clone();
            sorted.sort_unstable();
            assert_eq!(names, sorted, "`{prefix}` lines are out of order");
        }
    }
}
