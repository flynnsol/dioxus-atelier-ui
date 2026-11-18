//! Atelier UI: animated, themeable Dioxus components.
//!
//! Animation crates are wasm-only (see the project plan); never add them as plain
//! dependencies, or server builds stop hydrating.

/// Link clicks in a Dioxus desktop window (`use_desktop_links`); native `desktop` builds only.
#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
pub mod desktop_links;
pub mod elements;
pub mod fonts;
pub mod motion;
pub mod styles;
pub mod widgets;
pub mod theme;

pub mod prelude {
    //! Convenience re-exports for consumers.
    pub use crate::elements::{Alert, AlertDialog, AlertTone, AspectRatio, Avatar, AvatarGroup, AvatarPerson, AvatarSize, Badge, BadgeFill, BadgeSize, BadgeTone, Breadcrumb, BreadcrumbItem, Button, ButtonSize, ButtonVariant, Card, Checkbox, Combobox, EmptyState, Field, FieldControl, Footer, Hero, HeroVariant, HoverCard, HoverCardPlacement, Input, InputType, Kbd, Nav, Progress, RadioGroup, Section, SectionTone, Select, SelectOption, Separator, SeparatorOrientation, Skeleton, SkeletonShape, Slider, Spinner, Switch, Textarea, Toggle, ToggleGroup, ButtonGroup, ButtonGroupOrientation, InputGroup, Pagination, ScrollArea, ScrollAreaOrientation, Table, TableAlign, TableColumn, TableRow, TableRowState, OtpInput, Tooltip, TooltipPlacement, CodeBlock, HeroBackground, HeroAlign, HeroSize, HeroWidth, HeroMedia, HeroImage, HeroRatio, MessageRole, Message, Bubble, PromptInput, Suggestions, Suggestion, Reasoning, Attachment, Attachments, AttachmentKind, AttachmentStatus, InlineCitation, Sources, Source, Streaming, StreamingMarker, ToolCall, ToolCallState, ToastRegion, Toast, Toasts, use_toasts, MessageScroller, Popover, PopoverPlacement, Drawer, DrawerSide, Sheet, HeroStats, HeroStat, LogoStrip, LogoItem, EmailCapture, NavigationMenu, NavigationItem, NavigationTrigger, NavigationPanel, NavigationLinkCard, NavVariant, NavigationMenuStyle, NavigationPanelLayout, NavigationLinkCardStyle, ChainOfThought, ChainOfThoughtStep, ChainOfThoughtIcon, Task, TaskState, Queue, QueueItem, SubagentRun, Plan, PlanStep, Trace, TraceSpan, Sidebar, SidebarSection, SidebarItem, Resizable, ResizablePanel, ResizableOrientation, Calendar, CalendarLabels, CivilDate, Weekday, DatePicker, DataTable, DataColumn, DataSort, SortDirection, SortKind, FlowChart, FlowNode, FlowLink, BarChart, LineChart, AreaChart, ChartSeries, ChartFormat, Item, ItemGroup, Questionnaire, Question, QuestionKind, Answer, Confirmation, ConfirmationDecision, Terminal, TerminalLine, TerminalLineKind, terminal_push, terminal_text, StackTrace, StackFrame, parse_stack_trace, is_own, stack_trace_text, Menubar, MenubarMenu, MenubarItem, MenubarItemKind, CommandPalette, CommandGroup, CommandItem, CommandShortcut, DropdownMenu, DropdownMenuItem, DropdownMenuCheckboxItem, DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuGroup, DropdownMenuSub, DropdownMenuPlacement, ContextMenu, CopyButton, ThemeToggle, PalettePicker, Banner, BannerTone, Rating, StarFill, TestResults, TestSuite, TestCase, TestStatus, TestTotals, test_totals, test_proportions, test_summary, Checkpoint, ContextMeter, ContextSegment, ContextLevel, context_percent, segment_shares, format_tokens, ModelSelector, ModelOption, default_efforts, ContextMeterAlign, StatTile, Trend, TrendDirection, GoodWhen, PricingCard, PricingFeature, Testimonial, TestimonialVariant, FeatureGrid, Feature, Timeline, TimelineEvent, TimelineStatus, Stepper, Step, StepState, StepperOrientation, Marquee, MarqueeSpeed, MarqueeDirection, Dropzone, DroppedFile, FileProblem, TreeView, TreeNode, TreeIcon};
    pub use crate::fonts::Fonts;
    pub use crate::motion::{prefers_reduced_motion, Arrow, CountUp, Hover, PointerVars, Reveal, RevealSpeed, RollText};
    pub use crate::styles::Styles;
    pub use crate::widgets::{Accordion, AccordionGroup, Carousel, Modal, TabPanel, Tabs};
    pub use crate::theme::{use_theme, Palette, Resolved, Theme, ThemeContext, ThemeProvider};
}
