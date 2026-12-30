//! Zerx UI 的 Brayer 组件库。
//!
//! 应用在 `boot` 里调用一次 [`theme::install`],之后挂载组件。组件的动效只来自
//! [`primitives`],规则见仓库的 `docs/component-design.md`。

pub mod accordion;
pub mod ask_user_questions;
pub mod autocomplete;
pub mod badge;
pub mod banner;
pub mod breadcrumb;
pub mod button;
pub mod calendar;
pub mod card;
pub mod carousel_dots;
pub mod chat_message;
pub mod file_thumbnail;
pub mod checkbox;
pub mod checkbox_group;
mod choice;
pub mod code_block;
pub mod color;
pub mod color_picker;
pub mod combobox;
pub mod command_menu;
pub mod context_menu;
pub mod data_table;
pub mod date;
pub mod date_picker;
pub mod dialog;
pub mod dropdown;
pub mod field;
pub mod glyphs;
pub mod input;
pub mod input_message;
pub mod input_copy;
pub mod input_group;
pub mod kbd;
mod measure;
pub mod menu;
pub mod message_scroller;
pub mod number_field;
mod popover;
pub mod primitives;
pub mod queued_stack;
pub mod radio_group;
pub mod select;
pub mod sidebar;
pub mod slider;
pub mod switch;
pub mod table;
pub mod table_of_contents;
pub mod tabs;
pub mod textarea;
pub mod theme;
pub mod thinking_indicator;
pub mod thinking_steps;
pub mod toolbar;
pub mod code_tokenizer;
pub use code_block::CodeBlock;
#[rustfmt::skip]
pub mod tokens;
pub mod tooltip;

pub use brayer;
pub use accordion::{Accordion, AccordionHighlight, AccordionItem, AccordionType};
pub use ask_user_questions::{
	AskUserAnswer, AskUserAnswers, AskUserChipPosition, AskUserLayout, AskUserOption,
	AskUserQuestion, AskUserQuestions,
};
pub use autocomplete::{
	Autocomplete, AutocompleteContent, AutocompleteInput, AutocompleteItem, AutocompleteItemData,
};
pub use badge::{Badge, BadgeColor, BadgeVariant};
pub use banner::{
	Banner, BannerAction, BannerActions, BannerContrast, BannerDescription, BannerMotion,
	BannerStatus, BannerTitle, BannerVariant, Confirmation, ConfirmationState,
};
pub use breadcrumb::{
	BREADCRUMB_MENU, Breadcrumb, BreadcrumbButton, BreadcrumbItem, BreadcrumbLink, BreadcrumbList,
	BreadcrumbPage, BreadcrumbSeparator,
};
pub use button::{Button, ButtonSize, ButtonType, ButtonVariant};
pub use calendar::{Calendar, CalendarMode, CalendarOrientation, DayDetail, DayTone};
pub use color::{ColorFormat, ParsedColor};
pub use color_picker::{
	ColorPicker, ColorPickerPopover, ColorSwatch, ColorSwatchItem, ColorTile, TriggerLabelPosition,
};
pub use date::{CalendarValue, Date, DateMatcher, DateMatchers, HourCycle};
pub use date_picker::{DatePicker, DatePickerVariant, DatePreset, Time, TimeRange};
pub use card::{
	Card, CardAction, CardBorder, CardButton, CardButtonVariant, CardContent, CardDescription,
	CardFeature, CardFooter, CardGroup, CardHeader, CardIconPosition, CardImage, CardMedia,
	CardOrientation, CardTitle,
};
pub use carousel_dots::{Autoplay, CarouselDots};
pub use chat_message::{ChatFrom, ChatMessage};
pub use file_thumbnail::{Attachment, FileThumbnail};
pub use checkbox::Checkbox;
pub use checkbox_group::CheckboxGroup;
pub use radio_group::RadioGroup;
pub use select::{Select, SelectContent, SelectItem, SelectList, SelectTrigger, SelectVariant};
pub use sidebar::{
	Sidebar, SidebarButtonVariant, SidebarCallouts, SidebarCollapsible, SidebarContent,
	SidebarContext, SidebarDot, SidebarFooter, SidebarGroup, SidebarGroupAction,
	SidebarGroupActions, SidebarGroupContent, SidebarGroupLabel, SidebarHeader, SidebarInput,
	SidebarInset, SidebarMenu, SidebarMenuAction, SidebarMenuActions, SidebarMenuBadge,
	SidebarMenuButton, SidebarMenuItem, SidebarMenuSize, SidebarMenuSkeleton, SidebarMenuSub,
	SidebarMenuSubButton, SidebarMenuSubItem, SidebarPeek, SidebarProvider, SidebarSeparator,
	SidebarSide, SidebarStatus, SidebarSubSize, SidebarTrigger, SidebarVariant, use_sidebar,
};
pub use slider::{Slider, SliderValue, SliderVariant};
pub use switch::Switch;
pub use table::{Table, TableAlign, TableBody, TableCell, TableEmpty, TableHead, TableHeader, TableRow};
pub use table_of_contents::{TableOfContents, TableOfContentsAnchor, TocItem, TocSide};
pub use tabs::{Tabs, TabsItem, TabsList, TabsPanel};
pub use combobox::{
	Combobox, ComboboxChips, ComboboxContent, ComboboxInput, ComboboxItem, ComboboxItemData,
	ComboboxVariant,
};
pub use command_menu::{
	CommandMenu, CommandMenuDialog, CommandMenuFilters, CommandMenuFooter, CommandMenuHint,
	CommandMenuInput, CommandMenuItem, CommandMenuItemData, CommandMenuList, CommandMenuPlatform,
	CommandMenuShortcut, CommandMenuTab, CommandMenuTabs, command_menu_filter,
};
pub use context_menu::{ContextMenu, ContextMenuContent, ContextMenuTrigger};
pub use data_table::{
	CellAlign, ColumnType, DataTable, DataTableCellEdit, DataTableColumn, DataTableEmpty,
	DataTableFilter, DataTableFilterChips, DataTableFilterValue, DataTableFilters,
	DataTableOption, DataTableOptions, DataTablePagination, DataTablePinning, DataTableRowMove,
	DataTableSearch, DataTableSearchValue, DataTableSelectionBar, DataTableSort, DataTableState,
	DataTableTitle, DataTableView, DataTableViewOptions, DataTableViewState, DataTableViews,
	DataTableViewsOptions, DataTableViewsState, DateFilterOp, Expanded, FilterKind, Lines,
	OptionsFilterOp, Place, RowAction, TextFilterOp, UndoableRows, Value, data_table_actions,
	data_table_toolbar, move_rows, row_actions_column, row_handle_column, select_column, write_date,
};
pub use dialog::{
	DIALOG_SCROLLABLE, DIALOG_SETTINGS, DIALOG_SR_ONLY, Dialog, DialogClose, DialogContent,
	DialogDescription, DialogFooter, DialogHeader, DialogPosition, DialogSize, DialogTitle,
	DialogTrigger,
};
pub use dropdown::{
	Dropdown, DropdownAlign, DropdownContent, DropdownEmpty, DropdownLabel, DropdownMenu,
	DropdownSearch, DropdownSeparator, DropdownSide, DropdownSub, DropdownSubContent,
	DropdownSubTrigger, DropdownTrigger, MenuItem, Rows, can_create, create_item_label,
	filter_by_query,
};
pub use field::{
	Field, FieldContent, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldLegend,
	FieldLegendVariant, FieldOrientation, FieldSeparator, FieldSet, FieldTitle,
};
pub use glyphs::Glyph;
pub use input::{Input, InputType};
pub use input_copy::{InputCopy, InputCopyAlign, InputCopyVariant};
pub use input_message::{FilePick, InputMessage, InputMessageAttach, InputMessageStatus};
pub use message_scroller::{
	MessageScroller, MessageScrollerButton, MessageScrollerContent, MessageScrollerItem,
};
pub use queued_stack::{QueuedMessage, QueuedStack};
pub use input_group::{InputField, InputGroup};
pub use number_field::{NumberField, NumberFormat};
pub use textarea::Textarea;
pub use toolbar::{
	Toolbar, ToolbarButton, ToolbarGroup, ToolbarGroupType, ToolbarOrientation, ToolbarSeparator,
	ToolbarToggle, ToolbarVariant,
};
pub use thinking_indicator::ThinkingIndicator;
pub use thinking_steps::{
	ThinkingStep, ThinkingStepDetails, ThinkingStepImage, ThinkingStepSource, ThinkingStepSources,
	ThinkingStepStatus, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader,
};
pub use kbd::{Kbd, KbdGroup, KbdTone, KeyboardShortcut, Keys, ShortcutListener, ShortcutPlatform};
pub use tooltip::{FollowCursor, Tooltip, TooltipGroup, TooltipProvider, TooltipSide};
