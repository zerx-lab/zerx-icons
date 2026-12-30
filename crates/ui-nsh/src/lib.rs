//! Zerx UI 的 NSH 实现。组件用 Rust 写,同时以同名导出给 TSX。

use nsh_core::prelude::*;

pub mod accordion;
pub mod ask_user_questions;
pub mod calendar;
pub mod date;
pub mod date_picker;
mod popover;
pub mod toolbar;
pub mod badge;
pub mod banner;
pub mod breadcrumb;
pub mod button;
pub mod card;
pub mod code_block;
pub mod code_tokenizer;
mod color;
pub mod color_picker;
pub mod command_menu;
pub mod context_menu;
pub mod table;
pub mod table_of_contents;
pub mod data_table;
pub mod carousel_dots;
pub mod checkbox;
pub mod checkbox_group;
pub mod radio_group;
pub mod select;
pub mod autocomplete;
pub mod combobox;
pub mod slider;
pub mod switch;
pub mod tabs;
pub mod dropdown;
pub mod field;
pub mod input;
pub mod input_copy;
pub mod input_group;
pub mod number_field;
pub mod textarea;
pub mod thinking_indicator;
pub mod dialog;
pub mod glyphs;
pub mod kbd;
pub mod menu;
pub mod primitives;
pub mod theme;
pub mod tokens;
pub mod tooltip;
pub mod typography;
pub mod chat_message;
pub mod file_thumbnail;
pub mod input_message;
pub mod thinking_steps;
pub mod sidebar;

pub use sidebar::{
    Sidebar, SidebarAvatar, SidebarBar, SidebarCallout, SidebarCalloutBanner, SidebarCallouts,
    SidebarContent,
    SidebarFooter, SidebarGroup, SidebarGroupAction, SidebarGroupActions, SidebarGroupContent,
    SidebarGroupLabel, SidebarHeader, SidebarInput, SidebarInset, SidebarMenu, SidebarMenuAction,
    SidebarMenuActions, SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem,
    SidebarMenuSkeleton, SidebarMenuSub, SidebarMenuSubButton, SidebarMenuSubItem,
    SidebarProvider, SidebarRowChevron, SidebarSeparator, SidebarSnapshot, SidebarTopbar,
    SidebarTrigger,
    SidebarWorkspace,
};
pub use ask_user_questions::{
    AskUserAnswer, AskUserAnswers, AskUserChipPosition, AskUserLayout, AskUserOption,
    AskUserQuestion, AskUserQuestions,
};
pub use accordion::{
    Accordion, AccordionContent, AccordionGroup, AccordionHighlight, AccordionItem,
    AccordionTrigger, AccordionType, AccordionValue,
};
pub use toolbar::{
    Toolbar, ToolbarButton, ToolbarGroup, ToolbarGroupType, ToolbarOrientation, ToolbarSeparator,
    ToolbarToggle, ToolbarVariant,
};
pub use badge::Badge;
pub use banner::{
    Banner, BannerAction, BannerActions, BannerDescription, BannerTitle, Confirmation,
};
pub use card::{
    Card, CardAction, CardButton, CardContent, CardDescription, CardFeature, CardFooter, CardGroup,
    CardHeader, CardImage, CardMedia, CardTitle,
};
pub use carousel_dots::CarouselDots;
pub use button::Button;
pub use breadcrumb::{
    Breadcrumb, BreadcrumbButton, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink,
    BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
pub use checkbox::Checkbox;
pub use checkbox_group::{CheckboxGroup, CheckboxItem};
pub use radio_group::{RadioGroup, RadioItem};
pub use slider::Slider;
pub use switch::Switch;
pub use table_of_contents::{
    TableOfContents, TableOfContentsAnchor, TableOfContentsScroll, TocActive, TocItem, TocSide,
};
pub use tabs::{Tabs, TabsItem, TabsList, TabsPanel};
pub use dropdown::{
    Dropdown, DropdownContent, DropdownEmpty, DropdownLabel, DropdownMenu, DropdownSearch,
    DropdownSeparator, DropdownSub, DropdownSubContent, DropdownSubTrigger, DropdownTrigger,
};
pub use field::{
    Field, FieldContent, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldLegend,
    FieldSeparator, FieldSet, FieldTitle,
};
pub use input::Input;
pub use input_copy::InputCopy;
pub use input_group::{InputField, InputGroup};
pub use number_field::{
    NumberField, NumberFieldDecrement, NumberFieldGroup, NumberFieldIncrement, NumberFieldInput,
    NumberFieldScrubArea,
};
pub use textarea::Textarea;
pub use calendar::Calendar;
pub use date_picker::DatePicker;
pub use thinking_indicator::ThinkingIndicator;
pub use code_block::CodeBlock;
pub use autocomplete::{
    Autocomplete, AutocompleteContent, AutocompleteEmpty, AutocompleteInput, AutocompleteItem,
    AutocompleteList, AutocompleteMatch, AutocompleteStatus,
};
pub use combobox::{
    Combobox, ComboboxChips, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem,
    ComboboxList,
};
pub use color::{ColorFormat, ColorSwatchItem, ParsedColor};
pub use color_picker::{
    ColorPicker, ColorPickerPopover, ColorSwatch, ColorTile, TriggerLabelPosition,
};
pub use command_menu::{
    CommandMenu, CommandMenuDialog, CommandMenuEmpty, CommandMenuFilters, CommandMenuFooter,
    CommandMenuHint, CommandMenuInput, CommandMenuItem, CommandMenuItemData, CommandMenuList,
    CommandMenuShortcut, CommandMenuTab, CommandMenuTabs,
};
pub use context_menu::{ContextMenu, ContextMenuContent, ContextMenuTrigger};
pub use menu::MenuItem;
pub use select::{
    Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectSeparator, SelectTrigger,
};
pub use dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader,
    DialogSettings, DialogSettingsPart, DialogTitle, DialogTrigger,
};
pub use tooltip::{Tooltip, TooltipGroup, TooltipProvider};
pub use glyphs::Icon;
pub use data_table::{
    DataTable, DataTableFilterChips, DataTableFilters, DataTablePagination, DataTableProvider,
    DataTableSaveView, DataTableSearch, DataTableSelectionBar, DataTableTitle,
    DataTableViewOptions, DataTableViews,
};
pub use table::{
    Table, TableBody, TableCell, TableEmpty, TableHead, TableHeader, TableRow,
};
pub use kbd::{Kbd, KbdGroup, KeyboardShortcut, ShortcutPlatform};
pub use theme::{Page, SizeScope, Surface, ZxTheme};
pub use typography::Typography;
pub use chat_message::{ChatMessage, ChatMessageFrom};
pub use file_thumbnail::{FileThumbnail, ThumbnailFile};
pub use input_message::{
    InputMessage, InputMessageAttach, InputMessageStatus, MessageScroller, MessageScrollerButton,
    MessageScrollerContent, MessageScrollerItem, QueuedMessage, QueuedStack, queued_stack_height,
};
pub use thinking_steps::{
    ThinkingStep, ThinkingStepDetails, ThinkingStepImage, ThinkingStepSource, ThinkingStepSources,
    ThinkingStepStatus, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader,
};

#[native_module("zerx-ui-nsh")]
fn native(registry: &mut Registry) {
    registry.assets(assets!());
    registry
        .register::<Breadcrumb>()
        .register::<BreadcrumbList>()
        .register::<BreadcrumbItem>()
        .register::<BreadcrumbLink>()
        .register::<BreadcrumbButton>()
        .register::<BreadcrumbPage>()
        .register::<BreadcrumbEllipsis>()
        .register::<Accordion>()
        .register::<AccordionGroup>()
        .register::<AccordionItem>()
        .register::<AccordionTrigger>()
        .register::<AccordionContent>()
        .register::<Toolbar>()
        .register::<ToolbarButton>()
        .register::<ToolbarToggle>()
        .register::<ToolbarGroup>()
        .register::<ToolbarSeparator>();
    registry.register::<Calendar>().register::<DatePicker>();
    registry
        .register::<Field>()
        .register::<FieldSet>()
        .register::<FieldLegend>()
        .register::<FieldGroup>()
        .register::<FieldContent>()
        .register::<FieldLabel>()
        .register::<FieldTitle>()
        .register::<FieldDescription>()
        .register::<FieldSeparator>()
        .register::<FieldError>()
        .register::<Input>()
        .register::<Textarea>()
        .register::<InputCopy>()
        .register::<InputGroup>()
        .register::<InputField>()
        .register::<NumberField>()
        .register::<NumberFieldScrubArea>()
        .register::<NumberFieldGroup>()
        .register::<NumberFieldInput>()
        .register::<NumberFieldDecrement>()
        .register::<NumberFieldIncrement>()
        .register::<ZxTheme>()
        .register::<Page>()
        .register::<Surface>()
        .register::<SizeScope>()
        .register::<Typography>()
        .register::<Button>()
        .register::<Dropdown>()
        .register::<DropdownMenu>()
        .register::<DropdownTrigger>()
        .register::<DropdownContent>()
        .register::<DropdownSub>()
        .register::<DropdownSubTrigger>()
        .register::<DropdownSubContent>()
        .register::<DropdownSearch>()
        .register::<DropdownEmpty>()
        .register::<DropdownLabel>()
        .register::<DropdownSeparator>()
        .register::<MenuItem>()
        .register::<Select>()
        .register::<SelectTrigger>()
        .register::<SelectContent>()
        .register::<SelectItem>()
        .register::<SelectGroup>()
        .register::<SelectLabel>()
        .register::<SelectSeparator>()
        .register::<Icon>()
        .register::<Kbd>()
        .register::<KbdGroup>()
        .register::<KeyboardShortcut>()
        .register::<ShortcutPlatform>()
        .register::<Dialog>()
        .register::<DialogTrigger>()
        .register::<DialogContent>()
        .register::<DialogHeader>()
        .register::<DialogTitle>()
        .register::<DialogDescription>()
        .register::<DialogFooter>()
        .register::<DialogClose>()
        .register::<DialogSettings>()
        .register::<DialogSettingsPart>()
        .register::<Badge>()
        .register::<Banner>()
        .register::<BannerTitle>()
        .register::<BannerDescription>()
        .register::<BannerActions>()
        .register::<BannerAction>()
        .register::<Confirmation>()
        .register::<CarouselDots>()
        .register::<CardGroup>()
        .register::<Card>()
        .register::<CardHeader>()
        .register::<CardTitle>()
        .register::<CardDescription>()
        .register::<CardAction>()
        .register::<CardContent>()
        .register::<CardFooter>()
        .register::<CardMedia>()
        .register::<CardImage>()
        .register::<CardFeature>()
        .register::<CardButton>()
        .register::<Checkbox>()
        .register::<CheckboxGroup>()
        .register::<CheckboxItem>()
        .register::<RadioGroup>()
        .register::<RadioItem>()
        .register::<Switch>()
        .register::<Slider>()
        .register::<Tabs>()
        .register::<TabsList>()
        .register::<TabsItem>()
        .register::<TabsPanel>()
        .register::<Tooltip>()
        .register::<TooltipGroup>()
        .register::<TooltipProvider>()
        .register::<ThinkingIndicator>()
        .register::<CodeBlock>()
        .register::<ContextMenu>()
        .register::<ContextMenuTrigger>()
        .register::<ContextMenuContent>();
    registry
        .register::<Combobox>()
        .register::<ComboboxInput>()
        .register::<ComboboxChips>()
        .register::<ComboboxContent>()
        .register::<ComboboxList>()
        .register::<ComboboxItem>()
        .register::<ComboboxEmpty>();
    registry
        .register::<Autocomplete>()
        .register::<AutocompleteInput>()
        .register::<AutocompleteContent>()
        .register::<AutocompleteList>()
        .register::<AutocompleteItem>()
        .register::<AutocompleteEmpty>()
        .register::<AutocompleteStatus>()
        .register::<AutocompleteMatch>();
    registry
        .register::<CommandMenu>()
        .register::<CommandMenuDialog>()
        .register::<CommandMenuInput>()
        .register::<CommandMenuTabs>()
        .register::<CommandMenuFilters>()
        .register::<CommandMenuList>()
        .register::<CommandMenuItem>()
        .register::<CommandMenuEmpty>()
        .register::<CommandMenuFooter>()
        .register::<CommandMenuShortcut>();
    registry
        .register::<Table>()
        .register::<TableHeader>()
        .register::<TableBody>()
        .register::<TableRow>()
        .register::<TableHead>()
        .register::<TableCell>()
        .register::<TableEmpty>();
    // 每个组件都要在这里直接 `register::<T>()`:`#[native_module]` 只能按这种链拆开,
    // 经辅助函数注册的组件,没导入它的应用也会链接进去。
    registry
        .register::<DataTableProvider>()
        .register::<DataTable>()
        .register::<DataTableTitle>()
        .register::<DataTablePagination>()
        .register::<DataTableSearch>()
        .register::<DataTableFilters>()
        .register::<DataTableFilterChips>()
        .register::<DataTableViewOptions>()
        .register::<DataTableViews>()
        .register::<DataTableSaveView>()
        .register::<DataTableSelectionBar>();
    registry
        .register::<ChatMessage>()
        .register::<FileThumbnail>();
    registry
        .register::<SidebarProvider>()
        .register::<Sidebar>()
        .register::<SidebarInset>()
        .register::<SidebarTrigger>()
        .register::<SidebarTopbar>()
        .register::<SidebarHeader>()
        .register::<SidebarFooter>()
        .register::<SidebarBar>()
        .register::<SidebarWorkspace>()
        .register::<SidebarAvatar>()
        .register::<SidebarInput>()
        .register::<SidebarSeparator>()
        .register::<SidebarContent>()
        .register::<SidebarGroup>()
        .register::<SidebarGroupLabel>()
        .register::<SidebarGroupContent>()
        .register::<SidebarGroupAction>()
        .register::<SidebarGroupActions>()
        .register::<SidebarMenu>()
        .register::<SidebarMenuItem>()
        .register::<SidebarMenuButton>()
        .register::<SidebarRowChevron>()
        .register::<SidebarMenuAction>()
        .register::<SidebarMenuActions>()
        .register::<SidebarMenuBadge>()
        .register::<SidebarMenuSkeleton>()
        .register::<SidebarMenuSub>()
        .register::<SidebarMenuSubItem>()
        .register::<SidebarMenuSubButton>()
        .register::<SidebarCallouts>()
        .register::<SidebarCallout>()
        .register::<SidebarCalloutBanner>();
    registry
        .register::<InputMessage>()
        .register::<InputMessageAttach>()
        .register::<QueuedStack>()
        .register::<MessageScroller>()
        .register::<MessageScrollerContent>()
        .register::<MessageScrollerItem>()
        .register::<MessageScrollerButton>()
        .module::<input_message::QueuedStackMetrics>();
    registry
        .register::<TableOfContents>()
        .register::<TableOfContentsAnchor>()
        .register::<TableOfContentsScroll>();
    registry
        .register::<ColorPicker>()
        .register::<ColorPickerPopover>()
        .register::<ColorSwatch>()
        .register::<ColorTile>();
    registry
        .register::<ThinkingSteps>()
        .register::<ThinkingStepsHeader>()
        .register::<ThinkingStepsContent>()
        .register::<ThinkingStep>()
        .register::<ThinkingStepDetails>()
        .register::<ThinkingStepSources>()
        .register::<ThinkingStepSource>()
        .register::<ThinkingStepImage>();
    registry.register::<AskUserQuestions>();
}
