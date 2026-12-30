import type { Component } from "nsh";
import ColorPickerBasic from "./color-picker/basic";
import ColorPickerPopover from "./color-picker/popover";
import ColorPickerSwatches from "./color-picker/swatches";
import ColorPickerOklch from "./color-picker/oklch";
import ColorPickerControlled from "./color-picker/controlled";
import ColorPickerRemovable from "./color-picker/removable";
import ColorPickerPlayground from "./color-picker/playground";
import ButtonIcons from "./button/icons";
import ButtonLoading from "./button/loading";
import ButtonPlayground from "./button/playground";
import ButtonShortcut from "./button/shortcut";
import ButtonVariants from "./button/variants";
import KbdCombo from "./kbd/combo";
import KbdInverted from "./kbd/inverted";
import KbdKey from "./kbd/key";
import KbdListen from "./kbd/listen";
import KbdPlayground from "./kbd/playground";
import KbdProse from "./kbd/prose";

import ContextMenuBasic from "./context-menu/basic";
import ContextMenuFilter from "./context-menu/filter";
import ContextMenuPlayground from "./context-menu/playground";
import TableBasic from "./table/basic";
import TableEmptyDemo from "./table/empty";
import TablePlayground from "./table/playground";
import DataTableFilters from "./data-table/filters";
import DataTableLoading from "./data-table/loading";
import DataTableSavedViews from "./data-table/saved-views";
import DataTableSearchAndEmpty from "./data-table/search-and-empty";
import DataTableSelectionAndActions from "./data-table/selection-and-actions";
import DataTablePlayground from "./data-table/playground";
import DataTableSorting from "./data-table/sorting";
import DataTableEditableCells from "./data-table/editable-cells";
import DataTableRowReorder from "./data-table/row-reorder";
import DataTableSubRows from "./data-table/sub-rows";
import DataTableWrappedText from "./data-table/wrapped-text";
import DataTableColumnResizeAndReorder from "./data-table/column-resize-and-reorder";
import DataTableFrozenColumns from "./data-table/frozen-columns";
import DataTableKeyboardShortcuts from "./data-table/keyboard-shortcuts";
import DialogBasic from "./dialog/basic";
import DropdownBasic from "./dropdown/basic";
import DropdownCreateFromQuery from "./dropdown/create-from-query";
import DropdownGroups from "./dropdown/groups";
import DropdownMultipleSelection from "./dropdown/multiple-selection";
import DropdownPlayground from "./dropdown/playground";
import DropdownSearchable from "./dropdown/searchable";
import DropdownSearchableMultiple from "./dropdown/searchable-multiple";
import DropdownSubmenus from "./dropdown/submenus";
import DropdownTriggeredMenu from "./dropdown/triggered-menu";
import DialogPlayground from "./dialog/playground";
import DialogSizes from "./dialog/sizes";
import DialogWithSidebar from "./dialog/with-sidebar";
import Placeholder from "./placeholder/basic";
import ThinkingIndicatorBasic from "./thinking-indicator/basic";
import ThinkingIndicatorPlayground from "./thinking-indicator/playground";
import CodeBlockBasic from "./code-block/basic";
import CodeBlockHighlighted from "./code-block/highlighted";
import CodeBlockOutput from "./code-block/output";
import CodeBlockPlayground from "./code-block/playground";
import TooltipBasic from "./tooltip/basic";
import TooltipDelay from "./tooltip/delay";
import TooltipFollowCursor from "./tooltip/follow-cursor";
import TooltipGroup from "./tooltip/group";
import TooltipKeyboardShortcut from "./tooltip/keyboard-shortcut";
import TooltipPlacement from "./tooltip/placement";
import TooltipPlayground from "./tooltip/playground";
import TooltipRichContent from "./tooltip/rich-content";
import TooltipVerticalGroup from "./tooltip/vertical-group";
import InputBasic from "./input/basic";
import InputWithField from "./input/with-field";
import InputInvalid from "./input/invalid";
import InputDisabled from "./input/disabled";
import InputTypes from "./input/types";
import InputWithButton from "./input/with-button";
import InputPlayground from "./input/playground";
import TextareaBasic from "./textarea/basic";
import TextareaWithField from "./textarea/with-field";
import TextareaInvalid from "./textarea/invalid";
import TextareaDisabled from "./textarea/disabled";
import TextareaWithButton from "./textarea/with-button";
import TextareaPlayground from "./textarea/playground";
import FieldForm from "./field/form";
import FieldInput from "./field/input";
import FieldTextarea from "./field/textarea";
import FieldSelect from "./field/select";
import FieldCheckbox from "./field/checkbox";
import FieldChoiceCard from "./field/choice-card";
import FieldFieldset from "./field/fieldset";
import FieldValidationAndErrors from "./field/validation-and-errors";
import FieldHorizontal from "./field/horizontal";
import FieldSeparator from "./field/separator";
import FieldPlayground from "./field/playground";
import InputCopyBasic from "./input-copy/basic";
import InputCopyWithLabel from "./input-copy/with-label";
import InputCopyButtonVariant from "./input-copy/button-variant";
import InputCopyLeftAligned from "./input-copy/left-aligned";
import InputCopyDisabled from "./input-copy/disabled";
import InputCopyCopyCallback from "./input-copy/copy-callback";
import InputCopyPlayground from "./input-copy/playground";
import InputGroupBasic from "./input-group/basic";
import InputGroupMultipleFields from "./input-group/multiple-fields";
import InputGroupErrorState from "./input-group/error-state";
import InputGroupPlayground from "./input-group/playground";
import NumberFieldBasic from "./number-field/basic";
import NumberFieldWithField from "./number-field/with-field";
import NumberFieldScrubLabel from "./number-field/scrub-label";
import NumberFieldFormat from "./number-field/format";
import NumberFieldMinMaxStep from "./number-field/min-max-step";
import NumberFieldStates from "./number-field/states";
import NumberFieldPlayground from "./number-field/playground";

import CheckboxBasic from "./checkbox/basic";
import CheckboxWithDescription from "./checkbox/with-description";
import CheckboxInvalidAndDisabled from "./checkbox/invalid-and-disabled";
import CheckboxPlayground from "./checkbox/playground";
import CheckboxGroupBasic from "./checkbox-group/basic";
import CheckboxGroupPlayground from "./checkbox-group/playground";
import RadioGroupBasic from "./radio-group/basic";
import RadioGroupPlayground from "./radio-group/playground";
import SwitchBasic from "./switch/basic";
import SwitchDisabled from "./switch/disabled";
import SwitchPlayground from "./switch/playground";
import SliderDefault from "./slider/default";
import SliderDefaultFormat from "./slider/default-format";
import SliderScrubber from "./slider/scrubber";
import SliderDefaultDisabled from "./slider/default-disabled";
import SliderCompact from "./slider/compact";
import SliderRange from "./slider/range";
import SliderSteps from "./slider/steps";
import SliderNonUniformSteps from "./slider/non-uniform-steps";
import SliderValueDisplay from "./slider/value-display";
import SliderFormat from "./slider/format";
import SliderDisabled from "./slider/disabled";
import SliderPlayground from "./slider/playground";
import TabsBasic from "./tabs/basic";
import TabsWithIcons from "./tabs/with-icons";
import TabsActiveLabel from "./tabs/active-label";
import TabsPlayground from "./tabs/playground";

import AccordionMultipleExpand from "./accordion/multiple-expand";
import AccordionPlayground from "./accordion/playground";
import AccordionRowHighlight from "./accordion/row-highlight";
import AccordionSingleExpand from "./accordion/single-expand";
import AccordionStandalone from "./accordion/standalone";
import CommandMenuBasic from "./command-menu/basic";
import CommandMenuCustomRows from "./command-menu/custom-rows";
import CommandMenuDetails from "./command-menu/details";
import CommandMenuDialogDemo from "./command-menu/dialog";
import CommandMenuFilters from "./command-menu/filters";
import CommandMenuFooterHints from "./command-menu/footer-hints";
import CommandMenuPlayground from "./command-menu/playground";
import CommandMenuSuggestions from "./command-menu/suggestions";
import CommandMenuTabs from "./command-menu/tabs";
import ToolbarBasic from "./toolbar/basic";
import ToolbarDisabled from "./toolbar/disabled";
import ToolbarGhost from "./toolbar/ghost";
import ToolbarPlayground from "./toolbar/playground";
import ToolbarTextAndMenus from "./toolbar/text-and-menus";
import ToolbarVertical from "./toolbar/vertical";
import SelectBasic from "./select/basic";
import SelectVariants from "./select/variants";
import SelectWithIcons from "./select/with-icons";
import SelectGroups from "./select/groups";
import SelectScrollable from "./select/scrollable";
import SelectError from "./select/error";
import SelectDisabled from "./select/disabled";
import SelectPlayground from "./select/playground";
import BadgeSolid from "./badge/solid";
import BadgeDot from "./badge/dot";
import BadgeGhost from "./badge/ghost";
import BadgeColors from "./badge/colors";
import BadgePlayground from "./badge/playground";
import CardBasic from "./card/basic";
import CardGrid from "./card/grid";
import CardOutlined from "./card/outlined";
import CardSeparated from "./card/separated";
import CardPromo from "./card/promo";
import CardSelected from "./card/selected";
import CardPlayground from "./card/playground";
import BannerStatuses from "./banner/statuses";
import BannerIcon from "./banner/icon";
import BannerActionsDemo from "./banner/actions";
import BannerConfirmation from "./banner/confirmation";
import BannerConfirmationAiSdk from "./banner/confirmation-ai-sdk";
import BannerFixed from "./banner/fixed";
import BannerPlayground from "./banner/playground";
import CarouselDotsStatic from "./carousel-dots/static";
import CarouselDotsAutoplay from "./carousel-dots/autoplay";
import CarouselDotsPlayground from "./carousel-dots/playground";
import BreadcrumbBasic from "./breadcrumb/basic";
import BreadcrumbWithIcons from "./breadcrumb/with-icons";
import BreadcrumbLongStep from "./breadcrumb/long-step";
import BreadcrumbStepDropdown from "./breadcrumb/step-dropdown";
import BreadcrumbOpenOnClick from "./breadcrumb/open-on-click";
import BreadcrumbCollapsed from "./breadcrumb/collapsed";
import BreadcrumbCollapseOnOverflow from "./breadcrumb/collapse-on-overflow";
import BreadcrumbExpandInPlace from "./breadcrumb/expand-in-place";
import BreadcrumbCustomSeparator from "./breadcrumb/custom-separator";
import BreadcrumbFrameworkLinks from "./breadcrumb/framework-links";
import BreadcrumbPlayground from "./breadcrumb/playground";
import ChatMessageConversation from "./chat-message/conversation";
import ChatMessageRoles from "./chat-message/roles";
import ChatMessageAttachments from "./chat-message/attachments";
import ChatMessagePlayground from "./chat-message/playground";
import CalendarAvailable from "./calendar/available";
import CalendarBooked from "./calendar/booked";
import CalendarCellSize from "./calendar/cell-size";
import CalendarPlayground from "./calendar/playground";
import CalendarRange from "./calendar/range";
import CalendarSingle from "./calendar/single";
import CalendarStacked from "./calendar/stacked";
import CalendarWeekNumbers from "./calendar/week-numbers";
import DatePickerDate from "./date-picker/date";
import DatePickerRangePresets from "./date-picker/range-presets";
import DatePickerEventTime from "./date-picker/event-time";
import DatePickerSingleTime from "./date-picker/single-time";
import DatePickerBookedDays from "./date-picker/booked-days";
import DatePickerPlayground from "./date-picker/playground";
import ThinkingStepsBasic from "./thinking-steps/basic";
import ThinkingStepsMinimal from "./thinking-steps/minimal";
import ThinkingStepsStreaming from "./thinking-steps/streaming";
import ThinkingStepsStreamingText from "./thinking-steps/streaming-text";
import ThinkingStepsWithImages from "./thinking-steps/with-images";
import ThinkingStepsFullExample from "./thinking-steps/full-example";
import ThinkingStepsTrace from "./thinking-steps/trace";
import ThinkingStepsPlayground from "./thinking-steps/playground";
import TableOfContentsBasic from "./table-of-contents/basic";
import TableOfContentsHeadings from "./table-of-contents/headings";
import TableOfContentsPlayground from "./table-of-contents/playground";
import InputMessageBasic from "./input-message/basic";
import InputMessageSuggestions from "./input-message/suggestions";
import InputMessageAttachments from "./input-message/attachments";
import InputMessageQueuedMessages from "./input-message/queued-messages";
import InputMessageTranscript from "./input-message/transcript";
import InputMessageLeftSlot from "./input-message/left-slot";
import InputMessageRightSlot from "./input-message/right-slot";
import InputMessageSendHandler from "./input-message/send-handler";
import InputMessageDisabled from "./input-message/disabled";
import InputMessagePlayground from "./input-message/playground";
import AskMultipleQuestions from "./ask-user-questions/multiple-questions";
import AskMultiSelect from "./ask-user-questions/multi-select";
import AskWithOther from "./ask-user-questions/with-other";
import AskFreeText from "./ask-user-questions/free-text";
import AskFreeTextValidation from "./ask-user-questions/free-text-validation";
import AskSkippable from "./ask-user-questions/skippable";
import AskChipLeft from "./ask-user-questions/chip-left";
import AskStacked from "./ask-user-questions/stacked";
import AskControlled from "./ask-user-questions/controlled";
import AskPlayground from "./ask-user-questions/playground";
import SidebarLayoutSidebar from "./sidebar/layout-sidebar";
import SidebarLayoutFloating from "./sidebar/layout-floating";
import SidebarLayoutInset from "./sidebar/layout-inset";
import SidebarNesting from "./sidebar/nesting";
import SidebarActionsAndBadges from "./sidebar/actions-and-badges";
import SidebarHeaderFooterVertical from "./sidebar/header-footer-vertical";
import SidebarHeaderFooterHorizontal from "./sidebar/header-footer-horizontal";
import SidebarCalloutInlines from "./sidebar/callout-inlines";
import SidebarCalloutBanners from "./sidebar/callout-banners";
import SidebarPeekHover from "./sidebar/peek-hover";
import SidebarPeekClick from "./sidebar/peek-click";
import SidebarInDialog from "./sidebar/in-dialog";
import SidebarNoIconRail from "./sidebar/no-icon-rail";
import SidebarAlignment from "./sidebar/alignment";
import SidebarPlayground from "./sidebar/playground";

import ComboboxBasic from "./combobox/basic";
import ComboboxWithIcons from "./combobox/with-icons";
import ComboboxMultipleSelection from "./combobox/multiple-selection";
import ComboboxCreateFromQuery from "./combobox/create-from-query";
import ComboboxHidePicked from "./combobox/hide-picked";
import ComboboxVariants from "./combobox/variants";
import ComboboxLongList from "./combobox/long-list";
import ComboboxErrorDisabled from "./combobox/error-disabled";
import ComboboxPlayground from "./combobox/playground";
import AutocompleteBasic from "./autocomplete/basic";
import AutocompleteInlineCompletion from "./autocomplete/inline-completion";
import AutocompleteAsyncSearch from "./autocomplete/async-search";
import AutocompleteLimit from "./autocomplete/limit";
import AutocompleteCustomRows from "./autocomplete/custom-rows";
import AutocompleteDisabled from "./autocomplete/disabled";
import AutocompletePlayground from "./autocomplete/playground";

export interface LiveConfig {
  theme: "light" | "dark";
  accent: string;
  radius: "sharp" | "rounded" | "pill";
  size: "default" | "compact";
}

export interface LiveState {
  component: string;
  demo: string;
  config: LiveConfig | null;
  props?: Record<string, unknown>;
}

export interface DemoEntry {
  component: string;
  demo: string;
  view: Component<Record<string, unknown>>;
}

/** One line per `src/demos/<component>/<demo>.tsx`. */
export const demos: DemoEntry[] = [
  { component: "placeholder", demo: "basic", view: Placeholder },
  { component: "command-menu", demo: "basic", view: CommandMenuBasic },
  { component: "command-menu", demo: "details", view: CommandMenuDetails },
  { component: "command-menu", demo: "suggestions", view: CommandMenuSuggestions },
  { component: "command-menu", demo: "tabs", view: CommandMenuTabs },
  { component: "command-menu", demo: "filters", view: CommandMenuFilters },
  { component: "command-menu", demo: "dialog", view: CommandMenuDialogDemo },
  { component: "command-menu", demo: "footer-hints", view: CommandMenuFooterHints },
  { component: "command-menu", demo: "custom-rows", view: CommandMenuCustomRows },
  { component: "command-menu", demo: "playground", view: CommandMenuPlayground },
  { component: "accordion", demo: "standalone", view: AccordionStandalone },
  { component: "accordion", demo: "single-expand", view: AccordionSingleExpand },
  { component: "accordion", demo: "multiple-expand", view: AccordionMultipleExpand },
  { component: "accordion", demo: "row-highlight", view: AccordionRowHighlight },
  { component: "accordion", demo: "playground", view: AccordionPlayground },
  { component: "toolbar", demo: "basic", view: ToolbarBasic },
  { component: "toolbar", demo: "text-and-menus", view: ToolbarTextAndMenus },
  { component: "toolbar", demo: "vertical", view: ToolbarVertical },
  { component: "toolbar", demo: "ghost", view: ToolbarGhost },
  { component: "toolbar", demo: "disabled", view: ToolbarDisabled },
  { component: "toolbar", demo: "playground", view: ToolbarPlayground },
  { component: "thinking-indicator", demo: "basic", view: ThinkingIndicatorBasic },
  { component: "thinking-indicator", demo: "playground", view: ThinkingIndicatorPlayground },
  { component: "code-block", demo: "basic", view: CodeBlockBasic },
  { component: "code-block", demo: "highlighted", view: CodeBlockHighlighted },
  { component: "code-block", demo: "output", view: CodeBlockOutput },
  { component: "code-block", demo: "playground", view: CodeBlockPlayground },
  { component: "button", demo: "variants", view: ButtonVariants },
  { component: "button", demo: "icons", view: ButtonIcons },
  { component: "button", demo: "shortcut", view: ButtonShortcut },
  { component: "button", demo: "loading", view: ButtonLoading },
  { component: "button", demo: "playground", view: ButtonPlayground },
  { component: "kbd", demo: "key", view: KbdKey },
  { component: "kbd", demo: "combo", view: KbdCombo },
  { component: "kbd", demo: "prose", view: KbdProse },
  { component: "kbd", demo: "inverted", view: KbdInverted },
  { component: "kbd", demo: "listen", view: KbdListen },
  { component: "kbd", demo: "playground", view: KbdPlayground },
  { component: "context-menu", demo: "basic", view: ContextMenuBasic },
  { component: "context-menu", demo: "filter", view: ContextMenuFilter },
  { component: "context-menu", demo: "playground", view: ContextMenuPlayground },
  { component: "dropdown", demo: "basic", view: DropdownBasic },
  { component: "dropdown", demo: "groups", view: DropdownGroups },
  { component: "dropdown", demo: "triggered-menu", view: DropdownTriggeredMenu },
  { component: "dropdown", demo: "submenus", view: DropdownSubmenus },
  { component: "dropdown", demo: "multiple-selection", view: DropdownMultipleSelection },
  { component: "dropdown", demo: "searchable", view: DropdownSearchable },
  { component: "dropdown", demo: "searchable-multiple", view: DropdownSearchableMultiple },
  { component: "dropdown", demo: "create-from-query", view: DropdownCreateFromQuery },
  { component: "dropdown", demo: "playground", view: DropdownPlayground },
  { component: "dialog", demo: "basic", view: DialogBasic },
  { component: "dialog", demo: "sizes", view: DialogSizes },
  { component: "dialog", demo: "with-sidebar", view: DialogWithSidebar },
  { component: "dialog", demo: "playground", view: DialogPlayground },
  { component: "tooltip", demo: "basic", view: TooltipBasic },
  { component: "tooltip", demo: "placement", view: TooltipPlacement },
  { component: "tooltip", demo: "rich-content", view: TooltipRichContent },
  { component: "tooltip", demo: "keyboard-shortcut", view: TooltipKeyboardShortcut },
  { component: "tooltip", demo: "group", view: TooltipGroup },
  { component: "tooltip", demo: "vertical-group", view: TooltipVerticalGroup },
  { component: "tooltip", demo: "follow-cursor", view: TooltipFollowCursor },
  { component: "tooltip", demo: "delay", view: TooltipDelay },
  { component: "tooltip", demo: "playground", view: TooltipPlayground },
  { component: "input", demo: "basic", view: InputBasic },
  { component: "input", demo: "with-field", view: InputWithField },
  { component: "input", demo: "invalid", view: InputInvalid },
  { component: "input", demo: "disabled", view: InputDisabled },
  { component: "input", demo: "types", view: InputTypes },
  { component: "input", demo: "with-button", view: InputWithButton },
  { component: "input", demo: "playground", view: InputPlayground },
  { component: "textarea", demo: "basic", view: TextareaBasic },
  { component: "textarea", demo: "with-field", view: TextareaWithField },
  { component: "textarea", demo: "invalid", view: TextareaInvalid },
  { component: "textarea", demo: "disabled", view: TextareaDisabled },
  { component: "textarea", demo: "with-button", view: TextareaWithButton },
  { component: "textarea", demo: "playground", view: TextareaPlayground },
  { component: "field", demo: "form", view: FieldForm },
  { component: "field", demo: "input", view: FieldInput },
  { component: "field", demo: "textarea", view: FieldTextarea },
  { component: "field", demo: "select", view: FieldSelect },
  { component: "field", demo: "checkbox", view: FieldCheckbox },
  { component: "field", demo: "choice-card", view: FieldChoiceCard },
  { component: "field", demo: "fieldset", view: FieldFieldset },
  { component: "field", demo: "validation-and-errors", view: FieldValidationAndErrors },
  { component: "field", demo: "horizontal", view: FieldHorizontal },
  { component: "field", demo: "separator", view: FieldSeparator },
  { component: "field", demo: "playground", view: FieldPlayground },
  { component: "input-copy", demo: "basic", view: InputCopyBasic },
  { component: "input-copy", demo: "with-label", view: InputCopyWithLabel },
  { component: "input-copy", demo: "button-variant", view: InputCopyButtonVariant },
  { component: "input-copy", demo: "left-aligned", view: InputCopyLeftAligned },
  { component: "input-copy", demo: "disabled", view: InputCopyDisabled },
  { component: "input-copy", demo: "copy-callback", view: InputCopyCopyCallback },
  { component: "input-copy", demo: "playground", view: InputCopyPlayground },
  { component: "input-group", demo: "basic", view: InputGroupBasic },
  { component: "input-group", demo: "multiple-fields", view: InputGroupMultipleFields },
  { component: "input-group", demo: "error-state", view: InputGroupErrorState },
  { component: "input-group", demo: "playground", view: InputGroupPlayground },
  { component: "number-field", demo: "basic", view: NumberFieldBasic },
  { component: "number-field", demo: "with-field", view: NumberFieldWithField },
  { component: "number-field", demo: "scrub-label", view: NumberFieldScrubLabel },
  { component: "number-field", demo: "format", view: NumberFieldFormat },
  { component: "number-field", demo: "min-max-step", view: NumberFieldMinMaxStep },
  { component: "number-field", demo: "states", view: NumberFieldStates },
  { component: "number-field", demo: "playground", view: NumberFieldPlayground },
  { component: "color-picker", demo: "basic", view: ColorPickerBasic },
  { component: "color-picker", demo: "popover", view: ColorPickerPopover },
  { component: "color-picker", demo: "swatches", view: ColorPickerSwatches },
  { component: "color-picker", demo: "oklch", view: ColorPickerOklch },
  { component: "color-picker", demo: "controlled", view: ColorPickerControlled },
  { component: "color-picker", demo: "removable", view: ColorPickerRemovable },
  { component: "color-picker", demo: "playground", view: ColorPickerPlayground },
  { component: "checkbox", demo: "basic", view: CheckboxBasic },
  { component: "checkbox", demo: "with-description", view: CheckboxWithDescription },
  { component: "checkbox", demo: "invalid-and-disabled", view: CheckboxInvalidAndDisabled },
  { component: "checkbox", demo: "playground", view: CheckboxPlayground },
  { component: "checkbox-group", demo: "basic", view: CheckboxGroupBasic },
  { component: "checkbox-group", demo: "playground", view: CheckboxGroupPlayground },
  { component: "radio-group", demo: "basic", view: RadioGroupBasic },
  { component: "radio-group", demo: "playground", view: RadioGroupPlayground },
  { component: "switch", demo: "basic", view: SwitchBasic },
  { component: "switch", demo: "disabled", view: SwitchDisabled },
  { component: "switch", demo: "playground", view: SwitchPlayground },
  { component: "slider", demo: "default", view: SliderDefault },
  { component: "slider", demo: "default-format", view: SliderDefaultFormat },
  { component: "slider", demo: "scrubber", view: SliderScrubber },
  { component: "slider", demo: "default-disabled", view: SliderDefaultDisabled },
  { component: "slider", demo: "compact", view: SliderCompact },
  { component: "slider", demo: "range", view: SliderRange },
  { component: "slider", demo: "steps", view: SliderSteps },
  { component: "slider", demo: "non-uniform-steps", view: SliderNonUniformSteps },
  { component: "slider", demo: "value-display", view: SliderValueDisplay },
  { component: "slider", demo: "format", view: SliderFormat },
  { component: "slider", demo: "disabled", view: SliderDisabled },
  { component: "slider", demo: "playground", view: SliderPlayground },
  { component: "tabs", demo: "basic", view: TabsBasic },
  { component: "tabs", demo: "with-icons", view: TabsWithIcons },
  { component: "tabs", demo: "active-label", view: TabsActiveLabel },
  { component: "tabs", demo: "playground", view: TabsPlayground },
  { component: "select", demo: "basic", view: SelectBasic },
  { component: "select", demo: "variants", view: SelectVariants },
  { component: "select", demo: "with-icons", view: SelectWithIcons },
  { component: "select", demo: "groups", view: SelectGroups },
  { component: "select", demo: "scrollable", view: SelectScrollable },
  { component: "select", demo: "error", view: SelectError },
  { component: "select", demo: "disabled", view: SelectDisabled },
  { component: "select", demo: "playground", view: SelectPlayground },
  { component: "combobox", demo: "basic", view: ComboboxBasic },
  { component: "combobox", demo: "with-icons", view: ComboboxWithIcons },
  { component: "combobox", demo: "multiple-selection", view: ComboboxMultipleSelection },
  { component: "combobox", demo: "create-from-query", view: ComboboxCreateFromQuery },
  { component: "combobox", demo: "hide-picked", view: ComboboxHidePicked },
  { component: "combobox", demo: "variants", view: ComboboxVariants },
  { component: "combobox", demo: "long-list", view: ComboboxLongList },
  { component: "combobox", demo: "error-disabled", view: ComboboxErrorDisabled },
  { component: "combobox", demo: "playground", view: ComboboxPlayground },
  { component: "autocomplete", demo: "basic", view: AutocompleteBasic },
  { component: "autocomplete", demo: "inline-completion", view: AutocompleteInlineCompletion },
  { component: "autocomplete", demo: "async-search", view: AutocompleteAsyncSearch },
  { component: "autocomplete", demo: "limit", view: AutocompleteLimit },
  { component: "autocomplete", demo: "custom-rows", view: AutocompleteCustomRows },
  { component: "autocomplete", demo: "disabled", view: AutocompleteDisabled },
  { component: "autocomplete", demo: "playground", view: AutocompletePlayground },
  { component: "badge", demo: "solid", view: BadgeSolid },
  { component: "badge", demo: "dot", view: BadgeDot },
  { component: "badge", demo: "ghost", view: BadgeGhost },
  { component: "badge", demo: "colors", view: BadgeColors },
  { component: "badge", demo: "playground", view: BadgePlayground },
  { component: "card", demo: "basic", view: CardBasic },
  { component: "card", demo: "grid", view: CardGrid },
  { component: "card", demo: "outlined", view: CardOutlined },
  { component: "card", demo: "separated", view: CardSeparated },
  { component: "card", demo: "promo", view: CardPromo },
  { component: "card", demo: "selected", view: CardSelected },
  { component: "card", demo: "playground", view: CardPlayground },
  { component: "banner", demo: "statuses", view: BannerStatuses },
  { component: "banner", demo: "icon", view: BannerIcon },
  { component: "banner", demo: "actions", view: BannerActionsDemo },
  { component: "banner", demo: "confirmation", view: BannerConfirmation },
  { component: "banner", demo: "confirmation-ai-sdk", view: BannerConfirmationAiSdk },
  { component: "banner", demo: "fixed", view: BannerFixed },
  { component: "banner", demo: "playground", view: BannerPlayground },
  { component: "carousel-dots", demo: "static", view: CarouselDotsStatic },
  { component: "carousel-dots", demo: "autoplay", view: CarouselDotsAutoplay },
  { component: "carousel-dots", demo: "playground", view: CarouselDotsPlayground },
  { component: "breadcrumb", demo: "basic", view: BreadcrumbBasic },
  { component: "breadcrumb", demo: "with-icons", view: BreadcrumbWithIcons },
  { component: "breadcrumb", demo: "long-step", view: BreadcrumbLongStep },
  { component: "breadcrumb", demo: "step-dropdown", view: BreadcrumbStepDropdown },
  { component: "breadcrumb", demo: "open-on-click", view: BreadcrumbOpenOnClick },
  { component: "breadcrumb", demo: "collapsed", view: BreadcrumbCollapsed },
  { component: "breadcrumb", demo: "collapse-on-overflow", view: BreadcrumbCollapseOnOverflow },
  { component: "breadcrumb", demo: "expand-in-place", view: BreadcrumbExpandInPlace },
  { component: "breadcrumb", demo: "custom-separator", view: BreadcrumbCustomSeparator },
  { component: "breadcrumb", demo: "framework-links", view: BreadcrumbFrameworkLinks },
  { component: "breadcrumb", demo: "playground", view: BreadcrumbPlayground },
  { component: "table-of-contents", demo: "basic", view: TableOfContentsBasic },
  { component: "table-of-contents", demo: "headings", view: TableOfContentsHeadings },
  { component: "table-of-contents", demo: "playground", view: TableOfContentsPlayground },
  { component: "chat-message", demo: "conversation", view: ChatMessageConversation },
  { component: "chat-message", demo: "roles", view: ChatMessageRoles },
  { component: "chat-message", demo: "attachments", view: ChatMessageAttachments },
  { component: "chat-message", demo: "playground", view: ChatMessagePlayground },
  { component: "calendar", demo: "single", view: CalendarSingle },
  { component: "calendar", demo: "range", view: CalendarRange },
  { component: "calendar", demo: "stacked", view: CalendarStacked },
  { component: "calendar", demo: "booked", view: CalendarBooked },
  { component: "calendar", demo: "available", view: CalendarAvailable },
  { component: "calendar", demo: "cell-size", view: CalendarCellSize },
  { component: "calendar", demo: "week-numbers", view: CalendarWeekNumbers },
  { component: "calendar", demo: "playground", view: CalendarPlayground },
  { component: "date-picker", demo: "date", view: DatePickerDate },
  { component: "date-picker", demo: "range-presets", view: DatePickerRangePresets },
  { component: "date-picker", demo: "event-time", view: DatePickerEventTime },
  { component: "date-picker", demo: "single-time", view: DatePickerSingleTime },
  { component: "date-picker", demo: "booked-days", view: DatePickerBookedDays },
  { component: "date-picker", demo: "playground", view: DatePickerPlayground },
  { component: "data-table", demo: "playground", view: DataTablePlayground },
  { component: "data-table", demo: "sorting", view: DataTableSorting },
  { component: "data-table", demo: "search-and-empty", view: DataTableSearchAndEmpty },
  { component: "data-table", demo: "filters", view: DataTableFilters },
  { component: "data-table", demo: "saved-views", view: DataTableSavedViews },
  { component: "data-table", demo: "selection-and-actions", view: DataTableSelectionAndActions },
  { component: "data-table", demo: "loading", view: DataTableLoading },
  { component: "data-table", demo: "editable-cells", view: DataTableEditableCells },
  { component: "data-table", demo: "row-reorder", view: DataTableRowReorder },
  { component: "data-table", demo: "sub-rows", view: DataTableSubRows },
  { component: "data-table", demo: "wrapped-text", view: DataTableWrappedText },
  { component: "data-table", demo: "column-resize-and-reorder", view: DataTableColumnResizeAndReorder },
  { component: "data-table", demo: "frozen-columns", view: DataTableFrozenColumns },
  { component: "data-table", demo: "keyboard-shortcuts", view: DataTableKeyboardShortcuts },
  { component: "table", demo: "basic", view: TableBasic },
  { component: "table", demo: "empty", view: TableEmptyDemo },
  { component: "table", demo: "playground", view: TablePlayground },
  { component: "thinking-steps", demo: "basic", view: ThinkingStepsBasic },
  { component: "thinking-steps", demo: "minimal", view: ThinkingStepsMinimal },
  { component: "thinking-steps", demo: "streaming", view: ThinkingStepsStreaming },
  { component: "thinking-steps", demo: "streaming-text", view: ThinkingStepsStreamingText },
  { component: "thinking-steps", demo: "with-images", view: ThinkingStepsWithImages },
  { component: "thinking-steps", demo: "full-example", view: ThinkingStepsFullExample },
  { component: "thinking-steps", demo: "trace", view: ThinkingStepsTrace },
  { component: "thinking-steps", demo: "playground", view: ThinkingStepsPlayground },
  { component: "input-message", demo: "basic", view: InputMessageBasic },
  { component: "input-message", demo: "suggestions", view: InputMessageSuggestions },
  { component: "input-message", demo: "attachments", view: InputMessageAttachments },
  { component: "input-message", demo: "queued-messages", view: InputMessageQueuedMessages },
  { component: "input-message", demo: "transcript", view: InputMessageTranscript },
  { component: "input-message", demo: "left-slot", view: InputMessageLeftSlot },
  { component: "input-message", demo: "right-slot", view: InputMessageRightSlot },
  { component: "input-message", demo: "send-handler", view: InputMessageSendHandler },
  { component: "input-message", demo: "disabled", view: InputMessageDisabled },
  { component: "input-message", demo: "playground", view: InputMessagePlayground },
  { component: "ask-user-questions", demo: "multiple-questions", view: AskMultipleQuestions },
  { component: "ask-user-questions", demo: "multi-select", view: AskMultiSelect },
  { component: "ask-user-questions", demo: "with-other", view: AskWithOther },
  { component: "ask-user-questions", demo: "free-text", view: AskFreeText },
  { component: "ask-user-questions", demo: "free-text-validation", view: AskFreeTextValidation },
  { component: "ask-user-questions", demo: "skippable", view: AskSkippable },
  { component: "ask-user-questions", demo: "chip-left", view: AskChipLeft },
  { component: "ask-user-questions", demo: "stacked", view: AskStacked },
  { component: "ask-user-questions", demo: "controlled", view: AskControlled },
  { component: "ask-user-questions", demo: "playground", view: AskPlayground },
  { component: "sidebar", demo: "layout-sidebar", view: SidebarLayoutSidebar },
  { component: "sidebar", demo: "layout-floating", view: SidebarLayoutFloating },
  { component: "sidebar", demo: "layout-inset", view: SidebarLayoutInset },
  { component: "sidebar", demo: "nesting", view: SidebarNesting },
  { component: "sidebar", demo: "actions-and-badges", view: SidebarActionsAndBadges },
  { component: "sidebar", demo: "header-footer-vertical", view: SidebarHeaderFooterVertical },
  { component: "sidebar", demo: "header-footer-horizontal", view: SidebarHeaderFooterHorizontal },
  { component: "sidebar", demo: "callout-inlines", view: SidebarCalloutInlines },
  { component: "sidebar", demo: "callout-banners", view: SidebarCalloutBanners },
  { component: "sidebar", demo: "peek-hover", view: SidebarPeekHover },
  { component: "sidebar", demo: "peek-click", view: SidebarPeekClick },
  { component: "sidebar", demo: "in-dialog", view: SidebarInDialog },
  { component: "sidebar", demo: "no-icon-rail", view: SidebarNoIconRail },
  { component: "sidebar", demo: "alignment", view: SidebarAlignment },
  { component: "sidebar", demo: "playground", view: SidebarPlayground },
];

export function findDemo(component: string, demo: string) {
  return demos.find((entry) => entry.component === component && entry.demo === demo)?.view;
}
