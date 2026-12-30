//! Zerx UI 的 gpui 实现。行为与键盘复用 `gpui_kit::base`,外观和动效用本库的 token 与原语。
//!
//! ```ignore
//! gpui_kit::application().run(|cx| {
//!     zerx_ui_gpui::init(cx);
//!     // 打开窗口 …
//! });
//! ```

mod theme;
mod calendar;
mod color;
mod color_picker;
mod date;
mod date_picker;
mod popover;
mod ask_user_questions;
mod chat_message;
mod code_block;
mod code_tokenizer;
mod file_thumbnail;
mod input_message;
mod message_scroller;
mod queued_stack;
mod region;
mod thinking_indicator;
mod thinking_steps;
mod autocomplete;
mod combobox;
mod command_menu;
mod context_menu;
mod select;
pub mod badge;
pub mod banner;
pub mod button;
pub mod card;
pub mod carousel_dots;
pub mod checkbox;
pub mod checkbox_group;
pub mod dialog;
pub mod dropdown;
mod field;
pub mod glyphs;
mod input;
mod input_copy;
mod input_group;
pub mod kbd;
mod menu;
mod number_field;
pub mod primitives;
pub mod radio_group;
mod selection;
pub mod slider;
pub mod switch;
pub mod tabs;
mod textarea;
pub mod tokens;
pub mod tooltip;
mod accordion;
mod breadcrumb;
mod data_table;
mod sidebar;
pub use data_table::{
    ColumnType, DataTable, DataTableCellAlign, DataTableCellEdit, DataTableColumn,
    DataTableFilter, DataTableFilterChips, DataTableFilterValue, DataTableFilters,
    DataTableOption, DataTablePagination, DataTablePinning, DataTableRowMove, DataTableSearch,
    DataTableSearchValue, DataTableSelectionBar, DataTableSort, DataTableState, DataTableTitle,
    DataTableView, DataTableViewOptions, DataTableViewState, DataTableViews, DataTableViewsState,
    DateFilterOp, Expanded, FilterKind, Lines, OptionsFilterOp, Place, RowAction, TextFilterOp,
    UndoableRows, Value, move_rows, row_actions_column, row_handle_column, select_column,
};
mod table;
mod table_of_contents;
mod toolbar;
pub use sidebar::{
    Sidebar, SidebarAction, SidebarActions, SidebarBar, SidebarButtonVariant, SidebarCallout,
    SidebarCallouts, SidebarCollapsible, SidebarContent, SidebarContext, SidebarDot,
    SidebarFooter, SidebarGroup, SidebarHeader, SidebarInput, SidebarInset, SidebarMenu,
    SidebarMenuButton, SidebarMenuItem, SidebarMenuSize, SidebarMenuSub, SidebarMenuSubButton,
    SidebarMenuSubItem, SidebarPeek, SidebarProvider, SidebarSection, SidebarSeparator,
    SidebarSide, SidebarStatus, SidebarTopbar, SidebarTrigger, SidebarVariant, SidebarWorkspace,
    use_sidebar,
};
pub use table::{
    Table, TableAlign, TableBody, TableBodyPart, TableCell, TableEmpty, TableHead, TableHeader,
    TablePart, TableRow, TableRowCell,
};
pub use accordion::{
    Accordion, AccordionContent, AccordionGroup, AccordionHighlight, AccordionItem,
    AccordionPart, AccordionTrigger, AccordionType,
};
pub use breadcrumb::{
    Breadcrumb, BreadcrumbButton, BreadcrumbCrumb, BreadcrumbLink, BreadcrumbMenu,
    BreadcrumbPage, BreadcrumbSeparator,
};
pub use calendar::{Calendar, CalendarMode, CalendarOrientation, DayDetail, DayTone};
pub use date::{
    Availability, CalendarValue, Date, DateLocale, DateMatcher, DateMatchers, DateRange,
    HourCycle, MoveDateOptions, PickRules, Time, TimeRange, TimeSlot, date_label_slots,
    days_in_month, end_slots, format_date_label, format_duration, is_leap_year, iso_week,
    month_grid, move_date, nearest_slot, parse_date_input, parse_range_input, pick_range,
    pick_single, set_time_range, time_slots, week_number, weekend_range,
};
pub use date_picker::{DatePicker, DatePickerVariant, DatePreset};
pub use color::{
    ChannelSpec, ColorChannel, ColorFormat, ColorInput, ColorState, Hsva, Oklch, ParsedColor, Rgb,
    channel_text, channel_value, color_channels, format_color, format_hex, format_hsl,
    format_oklch, format_rgb, hsl_of, hsl_to_rgb, hsv_to_rgb, limit_channel, normalize_color,
    oklch_of, oklch_to_rgb, parse_color, parse_hsva, parsed_color, rgb_to_hsl, rgb_to_hsv,
    rgb_to_oklch, rgb255, set_channel, to_hsva,
};
pub use color_picker::{
    ColorLabelPosition, ColorPicker, ColorPickerPopover, ColorSwatch, ColorSwatchItem, ColorTile,
};
pub use table_of_contents::{
    TableOfContents, TableOfContentsAnchor, TableOfContentsScroll, TocItem, TocSide,
};
pub use toolbar::{
    Toolbar, ToolbarButton, ToolbarGroup, ToolbarGroupType, ToolbarPart, ToolbarSeparator,
    ToolbarToggle, ToolbarVariant,
};

/// 图标:`ZerxIcon` 配 `ZerxLine` / `ZerxSolid` 等常量,不需要登记资源。
pub use zerx_icons_gpui as icons;

pub use badge::Badge;
pub use badge::BadgeColor;
pub use badge::BadgeVariant;
pub use banner::BANNER_MOTION;
pub use banner::Banner;
pub use banner::BannerAction;
pub use banner::BannerActions;
pub use banner::BannerAppear;
pub use banner::BannerContrast;
pub use banner::BannerDescription;
pub use banner::BannerDismiss;
pub use banner::BannerMotion;
pub use banner::BannerPart;
pub use banner::BannerStatus;
pub use banner::BannerTitle;
pub use banner::BannerVariant;
pub use banner::Confirmation;
pub use banner::ConfirmationState;
pub use button::Button;
pub use button::ButtonIcon;
pub use button::ButtonSize;
pub use button::ButtonVariant;
pub use card::Card;
pub use card::CardAction;
pub use card::CardBorder;
pub use card::CardButton;
pub use card::CardButtonVariant;
pub use card::CardContent;
pub use card::CardDescription;
pub use card::CardFeature;
pub use card::CardFooter;
pub use card::CardGroup;
pub use card::CardHeader;
pub use card::CardHeaderPart;
pub use card::CardIconPosition;
pub use card::CardImage;
pub use card::CardMedia;
pub use card::CardOrientation;
pub use card::CardPart;
pub use card::CardTitle;
pub use carousel_dots::CarouselAutoplay;
pub use carousel_dots::CarouselDots;
pub use checkbox::Checkbox;
pub use checkbox_group::CheckboxGroup;
pub use checkbox_group::CheckboxItem;
pub use radio_group::RadioGroup;
pub use radio_group::RadioItem;
pub use slider::Slider;
pub use slider::SliderValue;
pub use slider::SliderValuePosition;
pub use slider::SliderVariant;
pub use switch::Switch;
pub use tabs::Tabs;
pub use tabs::TabsItem;
pub use tabs::TabsList;
pub use tabs::TabsPanel;
pub use tabs::TabsPart;
pub use dialog::Dialog;
pub use dialog::DialogClose;
pub use dialog::DialogContent;
pub use dialog::DialogDescription;
pub use dialog::DialogFooter;
pub use dialog::DialogHeader;
pub use dialog::DialogPosition;
pub use dialog::DialogSize;
pub use dialog::DialogTitle;
pub use dialog::DialogTrigger;
pub use dropdown::Align;
pub use dropdown::Dropdown;
pub use dropdown::DropdownContent;
pub use dropdown::DropdownEmpty;
pub use dropdown::DropdownLabel;
pub use dropdown::DropdownMenu;
pub use dropdown::DropdownPart;
pub use dropdown::DropdownSearch;
pub use dropdown::DropdownSeparator;
pub use dropdown::DropdownSub;
pub use dropdown::DropdownSubContent;
pub use dropdown::DropdownSubPart;
pub use dropdown::DropdownSubTrigger;
pub use dropdown::DropdownTrigger;
pub use dropdown::can_create;
pub use dropdown::create_item_label;
pub use dropdown::filter_by_query;
pub use field::Field;
pub use field::FieldContent;
pub use field::FieldControl;
pub use field::FieldDescription;
pub use field::FieldError;
pub use field::FieldGroup;
pub use field::FieldLabel;
pub use field::FieldLegend;
pub use field::FieldLegendVariant;
pub use field::FieldOrientation;
pub use field::FieldSeparator;
pub use field::FieldSet;
pub use field::FieldTitle;
pub use field::field_control;
pub use glyphs::Glyph;
pub use glyphs::GlyphIcon;
pub use glyphs::glyph;
pub use input::Input;
pub use input::InputType;
pub use input_copy::InputCopy;
pub use input_copy::InputCopyAlign;
pub use input_copy::InputCopyVariant;
pub use input_group::InputField;
pub use input_group::InputGroup;
pub use number_field::NumberField;
pub use number_field::NumberFormat;
pub use number_field::format_number;
pub use number_field::parse_number;
pub use textarea::Textarea;
pub use kbd::KEYBOARD_SCOPE;
pub use kbd::Kbd;
pub use kbd::KbdGroup;
pub use kbd::KbdKeys;
pub use kbd::KbdTone;
pub use kbd::KeyboardShortcut;
pub use kbd::Shortcut;
pub use kbd::aria_key_shortcuts;
pub use kbd::is_mac_platform;
pub use kbd::shortcut_caps;
pub use menu::MenuEntry;
pub use menu::MenuIcon;
pub use menu::MenuItem;
pub use autocomplete::Autocomplete;
pub use autocomplete::AutocompleteContent;
pub use autocomplete::AutocompleteInput;
pub use autocomplete::AutocompleteItem;
pub use autocomplete::AutocompleteSlot;
pub use autocomplete::autocomplete_match;
pub use combobox::Combobox;
pub use combobox::ComboboxContent;
pub use combobox::ComboboxInput;
pub use combobox::ComboboxItem;
pub use combobox::ComboboxSlot;
pub use combobox::ComboboxVariant;
pub use command_menu::CommandMenu;
pub use command_menu::CommandMenuDialog;
pub use command_menu::CommandMenuFilters;
pub use command_menu::CommandMenuFooter;
pub use command_menu::CommandMenuInput;
pub use command_menu::CommandMenuItem;
pub use command_menu::CommandMenuList;
pub use command_menu::CommandMenuSlot;
pub use command_menu::CommandMenuTab;
pub use command_menu::CommandMenuTabs;
pub use context_menu::ContextMenu;
pub use context_menu::ContextMenuContent;
pub use context_menu::ContextMenuTrigger;
pub use select::Select;
pub use select::SelectContent;
pub use select::SelectGroup;
pub use select::SelectItem;
pub use select::SelectLabel;
pub use select::SelectPart;
pub use select::SelectSeparator;
pub use select::SelectSlot;
pub use select::SelectTrigger;
pub use select::SelectVariant;
pub use primitives::*;
pub use theme::*;
pub use tooltip::Tooltip;
pub use tooltip::TooltipContent;
pub use tooltip::TooltipGroup;
pub use tooltip::TooltipProvider;

pub use ask_user_questions::{
    AskUserAnswer, AskUserAnswers, AskUserChipPosition, AskUserLayout, AskUserOption,
    AskUserQuestion, AskUserQuestions,
};
pub use chat_message::{ChatFrom, ChatMessage};
pub use code_block::CodeBlock;
pub use code_tokenizer::{
    CodeLanguage, CodeToken, CodeTokenType, code_language, token_lines, tokenize,
};
pub use file_thumbnail::{Attachment, FileThumbnail};
pub use input_message::{InputMessage, InputMessageAttach, InputMessageStatus};
pub use message_scroller::{
    MessageScroller, MessageScrollerButton, MessageScrollerContent, MessageScrollerHandle,
    MessageScrollerItem, MessageScrollerPart,
};
pub use queued_stack::{QueuedMessage, QueuedStack, queued_stack_height};
pub use thinking_indicator::ThinkingIndicator;
pub use thinking_steps::{
    ThinkingStep, ThinkingStepDetails, ThinkingStepImage, ThinkingStepSource,
    ThinkingStepSources, ThinkingStepStatus, ThinkingSteps, ThinkingStepsContent,
    ThinkingStepsHeader, ThinkingStepsPart, thinking_step_href,
};

/// 初始化 gpui-base、内置字体和主题。打开窗口前调用一次。
pub fn init(cx: &mut gpui_kit::App) {
    gpui_kit::base::init(cx);
    if !cx.has_global::<ZxTheme>() {
        primitives::load_fonts(cx);
    }
    theme::init(cx);
}
