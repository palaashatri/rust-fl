# SwingX and JIDE: what is where

`flatlaf-swingx` contains SwingX 1.6.5-1 and `flatlaf-jide-oss` contains the JIDE Common Layer 3.7.15.
Both were written from the public API and by comparing the behavior of the Java libraries. No code was copied, because these
libraries have other licenses than FlatLaf.

Most classes have the same name in Rust, or their name is in the documentation of the Rust item, so searching for the
Java name in the documentation finds them. This page lists all other public classes: those that are something else in Rust
and those that do not exist, with the reason. The section "Methods" tells which methods do not exist.

## Rules for both libraries

- **Abstract classes, listeners and events**: A trait or a struct with functions replaces an interface and its `Abstract…` and `Default…` classes.
  Listeners are closures (`on_change`, `add_listener`), and event objects are their parameters.
- **UI delegates**: FlatLaf replaces the delegates of both libraries. Components have a delegate of FlatLaf or paint themselves.
  Therefore the delegates, borders and icons for other look and feels are not ported: the packages `org.jdesktop.swingx.plaf.…` and
  `com.jidesoft.plaf.…` (Aqua, Eclipse, Metal, Office 2003, 2007 and 2010, VSNet, Windows, Xerto, Synth, Nimbus, Motif).
- **Resources**: English texts are in the code and can be replaced with UI defaults. Icons were drawn new.

## SwingX

| Java | Rust |
|---|---|
| `AbstractLayoutManager` | trait `LayoutManager` in `flatlaf` |
| `AbstractPatternPanel` | `JXFindPanel`, `JXSearchPanel` |
| `AlphaPaintable`, `TranslucentRepaintManager`, `RepaintManagerX`, `ForwardingRepaintManager` | alpha of `JXPanel`; there is no repaint manager |
| `JXTableHeader` | header of `JXTable`; tool tips are set with `TableColumnExt::set_tool_tip_text` |
| `Mnemonicable` | `Component::set_mnemonic` |
| `SwingXUtilities` | functions for component trees in `flatlaf` (`set_left_to_right_tree`, `update_component_tree_ui`) and `flatlaf_jide_oss::ui_utils` |
| `action.ActionFactory`, `ToggleActionPropertyChangeListener` | `action::Action` with `set_state_action`, `Action::bind` |
| `auth.JAASLoginService`, `JDBCLoginService` | `LoginService::new` with a function that checks user name and password with PAM, a database etc. |
| `auth.LoginAdapter` | `LoginService::add_listener` |
| `autocomplete.AutoCompleteDecorator`, `AutoComplete`, `AutoCompleteDocument`, `AutoCompleteStyledDocument`, `DelegatingDocumentEvent`, `TextComponentAdaptor`, `AutoCompleteComboBoxEditor` | `autocomplete::{decorate_text, decorate_list, decorate_combo_box}` |
| `auth.UserPermissions` | functions in `auth::user_permissions` |
| `autocomplete.ComboBoxCellEditor` | `flatlaf::swing::table::DefaultCellEditor` with a decorated combo box |
| `beans.AbstractBean`, `event.EventListenerMap`, `TreeExpansionBroadcaster` | `Component::add_property_listener` and the listeners of the components, which are closures |
| `event.WeakEventListenerList` | `utilities::WeakListeners` |
| `graphics.FilterComposite` | `blend::draw_filtered` |
| `calendar.AbstractDateSelectionModel`, `event.DateSelectionListener` | `DateSelectionModel` |
| `combobox.ListModelComboBoxWrapper` | `combobox::combo_box` |
| `decorator.AbstractHighlighter`, `FontHighlighter`, `IconHighlighter`, `ResetDTCRColorHighlighter` | functions of `highlighter::Highlighter` (`font`, `icon`); renderers are always reset |
| `error.ErrorEvent` | parameter of `ErrorSupport::add_listener` |
| `event.TableColumnModelExtListener` | `Component::on_change` of the table |
| `hyperlink.EditorPaneLinkVisitor` | `HyperlinkAction::show_in` (files; other URLs are opened in the web browser, because there is no HTTP client) |
| `icon.ColumnControlIcon` | `icons::column_control_icon` |
| `image.AbstractFilter` | trait `image_filters::ImageFilter` |
| `multislider.AbstractMultiThumbModel`, `ThumbDataListener` | `MultiThumbModel` |
| `painter.PainterUtils` | functions of `painter::Painter` and `paintable` |
| `renderer.AbstractRenderer`, `DefaultVisuals`, `JRendererCheckBox`, `JRendererLabel`, `JRendererPanel`, `JXRendererHyperlink`, `WrappingIconPanel`, `IconAware`, `PainterAware` | the providers in `renderer` configure usual components |
| `renderer.ListCellContext`, `TableCellContext`, `TreeCellContext` | `renderer::CellContext` |
| `rollover.RolloverController`, `RolloverProducer`, `RolloverRenderer`, `ListRolloverController`, `ListRolloverProducer`, `TableRolloverController`, `TableRolloverProducer`, `TreeRolloverController`, `TreeRolloverProducer` | `set_rollover_enabled` of list, table and tree |
| `search.ListSearchable`, `TableSearchable`, `TreeSearchable` | `search::CellSearchable` |
| `search.PatternMatcher` | parameter of `JXFindPanel::on_match` |
| `sort.SortController`, `DefaultSortController`, `ListSortController`, `TableSortController`, `SortUtils` | functions for sorting of `JXTable` and `JXList` |
| `sort.StringValueProvider`, `StringValueRegistry` | `string_at` of `JXTable`, `JXList` and `JXTree` |
| `table.ColumnControlPopup` | menu of the column control button |
| `table.DefaultTableColumnModelExt`, `TableColumnModelExt` | `JXTable::columns_ext` |
| `table.NumberEditorExt`, `NumberEditorNumberFormat` | `table_utilities::NumberCellEditor` |
| `table.TableRowHeightController`, `TableUtilities` | `table_utilities` |
| `tips.DefaultTip`, `DefaultTipOfTheDayModel`, `TipOfTheDayModel` | `Tip` |
| `tree.DefaultXTreeCellEditor`, `DefaultXTreeCellRenderer` | default editor and renderer of `JXTree` |
| `tree.TreeModelSupport`, `TreeUtilities`, `treetable.AbstractMutableTreeTableNode`, `AbstractTreeTableModel`, `DefaultMutableTreeTableNode`, `MutableTreeTableNode`, `TreeTableNode`, `TreeTableModelProvider`, `TreeTableCellEditor` | `TreeTableModel`, `DefaultTreeTableModel`; nodes are identified by numbers |
| `treetable.SimpleFileSystemModel` | `FileSystemModel` |

Not ported:

| Java | Reason |
|---|---|
| `JXApplet`, `util.JVM` | applets and Java versions |
| `autocomplete.workarounds.MacOSXPopupLocationFix` | workaround for a bug of Swing |
| `beans.AbstractSerializableBean`, `util.Contract`, all `BeanInfo` classes | serialization, design tools and assertions of Java; the compiler checks for missing values |
| `graphics.Graphics2DFacade` | base class for graphics contexts that forward to another one; `Graphics2D` is a struct |
| `search.NativeSearchFieldSupport` | search fields painted by Aqua |

## JIDE Common Layer

| Java | Rust |
|---|---|
| `comparator.BooleanComparator`, `CalendarComparator`, `DateComparator`, `NumberComparator` | functions in `comparator` |
| `comparator.ComparableComparator`, `FastComparableComparator` | `comparator::compare_default` |
| `comparator.PrioritizedObjectComparator` | `comparator::prioritized_comparator` |
| `converter.AbstractContext`, `ConverterContextSupport` | `Context` |
| `converter.ByteConverter`, `CurrencyConverter`, `FloatConverter`, `LongConverter`, `NaturalNumberConverter`, `NumberFormatConverter`, `ShortConverter` | `converter::NumberConverter` with a `NumberKind` or a format |
| `converter.CalendarConverter`, `YearNameConverter` | `converter::DateConverter`, context `YEAR_NAME` |
| `converter.DimensionConverter`, `InsetsConverter`, `PointConverter`, `RectangleConverter` | `converter::GeometryConverter` |
| `dialog.AbstractPage`, `MultiplePageDialogPane` | `DialogPage`, `MultiplePageDialog` |
| `dialog.DialogPageListCellRenderer`, `DialogPageTreeCellRenderer`, `MutableTreeNodeEx`, `TreeIconsFactory` | list and tree of `MultiplePageDialog` |
| `grouper.AbstractObjectGrouper`, `DefaultObjectGrouper`, `DateDayOfMonthGrouper`, `DateDayOfWeekGrouper`, `DateDayOfWeekInMonthGrouper`, `DateDayOfYearGrouper`, `DateQuarterGrouper`, `DateWeekOfMonthGrouper`, `DateWeekOfYearGrouper` | `grouper::DefaultGrouper`, `grouper::DateGrouper` |
| `hints.AbstractIntelliHints`, `AbstractListIntelliHints` | `IntelliHints` with a hint provider |
| `icons.CheckBoxIcon`, `MenuCheckIcon`, `swing.TristateCheckBoxIcon` | icons of the FlatLaf check boxes |
| `icons.ColorFilter`, `TintFilter`, `IconsFactory` | `icons::{brighter_image, darker_image, tinted_image, gray_image, filtered_icon, overlay_icons, component_image, …}` |
| `popup.JidePopupFactory`, `swing.PopupWindow`, `HeavyweightWrapper` | `JidePopup`; `flatlaf-winit` decides whether popups are native windows |
| `range.BigDecimalRange`, `converter.BigDecimalConverter`, `utils.BigDecimalMathUtils` | `decimal::{DecimalRange, DecimalConverter}` and functions in `decimal` |
| `range.AbstractNumericRange`, `AbstractRange`, `Positionable` | `NumericRange`, trait `Range`, `Category` |
| `swing.Alignable`, `AlignmentSupport` | `set_orientation` of buttons and labels |
| `swing.AnimatorListener` | `Animator::add_listener` |
| `swing.CheckBoxListCellRenderer`, `CheckBoxListModel`, `CheckBoxListSelectionModel`, `CheckBoxTreeSelectionModel` | functions of `CheckBoxList` and `CheckBoxTree` |
| `swing.ClickThroughStyledLabel` | `support::click_through_label` |
| `swing.ComboBoxSearchable`, `ListSearchable`, `TextComponentSearchable`, `SearchableProvider`, `WholeWordsSupport`, `event.SearchableListener` | `install_searchable`, `SearchOptions` |
| `swing.ContentContainer`, `TransparentComponentWrapper` | `Component::panel` |
| `swing.DelegateAction` | `support::delegate_key` |
| `swing.DelegateMouseInputListener`, `DelegateMouseListener`, `DelegateMouseMotionListener`, `MouseInputListeners` | `flatlaf::ui::add_event_handler`, which accepts several handlers |
| `swing.JCellRendererPane` | `flatlaf::swing::renderer::paint_renderer` |
| `swing.LegacyCheckBoxTree`, `LegacyCheckBoxTreeCellRenderer`, `LegacyCheckBoxTreeSelectionModel`, `LegacyTristateCheckBox` | `CheckBoxTree`, `TristateCheckBox`, which replaced them also in Java |
| `swing.NullButton`, `NullCheckBox`, `NullJideButton`, `NullLabel`, `NullPanel`, `NullRadioButton`, `NullTristateCheckBox` | `support::inherit_style` |
| `swing.WeakPropertyChangeListener` | `flatlaf_swingx::utilities::WeakListeners`, or a closure with a `Weak` reference |
| `swing.DefaultSplitButtonModel`, `SplitButtonModel`, `TristateButtonModel`, `ComponentStateSupport` | state functions of `JideSplitButton` and `TristateCheckBox` |
| `swing.IContour` | `Contour` |
| `swing.JToolTipFactory` | `styled_tool_tip` |
| `swing.JideComboBox` | `Component::combo_box`; FlatLaf has the same style for all combo boxes |
| `swing.JideScrollPaneConstants`, `JideSplitPaneLayout` | constants of `JideScrollPane`, `JideSplitPane` |
| `swing.NavigationComponent` | `NavigationHelper` |
| `swing.Overlay…` (`OverlayCheckBox`, `OverlayComboBox`, `OverlayPasswordField`, `OverlayRadioButton`, `OverlayTextArea`, `OverlayTextField`) | `Overlayable` works with all components |
| `swing.ResizableSupport`, `ResizableMouseInputAdapter` | `Resizable` |
| `swing.ShadowRenderer` | `create_shadow` |
| `swing.StringConverter` | `JideTabbedPane::set_title_converter` |
| `swing.TabColorProvider` | `Component::set_tab_background_at`, `set_tab_foreground_at` |
| `swing.TabEditingListener`, `TabEditingValidator` | `JideTabbedPane::add_tab_editing_listener`, `set_tab_title_validator`, `set_tab_editing_start_validator` |
| `swing.VisibilityFocusTraversalPolicy` | `Component::set_focus_traversal_excluded`; hidden components are never focused |
| `utils.AbstractWildcardSupport`, `DefaultWildcardSupport` | `utils::WildcardSupport` |
| `utils.Base64` | `utils::{base64_encode, base64_encode_gzip, base64_decode}`; no Java objects |
| `utils.BasicTransferable` | `flatlaf::swing::dnd` |
| `utils.SwingWorker`, `AccumulativeRunnable` | `std::thread` and `flatlaf_winit::ui_thread()` |
| `utils.SystemInfo` | `flatlaf::util::system_info` |
| `utils.BooleanUtils`, `ColorUtils`, `DateUtils`, `HtmlUtils`, `MathUtils`, `StringUtils` | functions in `utils`; minimum and maximum are functions of iterators |
| `utils.JideFocusTracker` | `flatlaf::ui::focus::add_focus_listener`, `flatlaf_swingx::utilities::CompoundFocusListener` |
| `validation.RowValidationObject`, `RowValidationResult` | `validation::{ValidationObject, ValidationResult}` |

Not ported:

| Java | Reason |
|---|---|
| `icons.JideIconsFactory`, `NetworkIconSet`, `swing.SearchableBarIconsFactory` | names of the image files of JIDE |
| `swing.TopLevelMenuContainer`, `DraggableHandle` | interfaces without methods that mark components of the commercial JIDE products |
| `swing.GradientCache`, `GradientCacheEntry`, `GradientInfo`, `SoftHashMap`, `SwingLazyValue` | caches that are not needed |
| `utils.ActionSupportForJDK5`, `ReflectionUtils`, `SecurityUtils`, `SwingPropertyChangeSupport`, `TypeUtils`, `jdk.JdkSpecificClass` | for differences between Java versions, reflection and classes of numbers |
| `utils.ThreadCheckingRepaintManager` | the compiler checks that components are used in one thread |
| `utils.LoggerUtils`, `converter.XmlUtils` | for the logging and the reflection of Java |
| `utils.FontFilesResource`, `PersistenceUtilsCallback`, `ProductNames`, `ResourceProvider`, `grouper.GroupResources`, `converter.Resource` | resources and names of JIDE products |

## Methods

Methods often have another name, or are replaced by closures, public fields or functions of `Component`. These kinds of methods do not exist:

- Protected methods and factory methods to be overridden in subclasses (`create…`), and methods to install and remove Java listeners.
- Options that have no effect with FlatLaf in Java, e.g. the color provider and the options for automatic focus of `JideTabbedPane`.
- Constructors and options for Java windows and graphics devices, e.g. `GraphicsConfiguration` and heavyweight popups.
- Image formats other than PNG for writing images.
- `Searchable.reverseFindFromCursor`: same as `find_from_cursor`. `MultiplePageDialog.setInitialPageTitle`: use `set_current_page` before `show`.

## Known differences

- `RSyntaxTextArea` is not part of these libraries. It is ported in the crate `flatlaf-rsyntaxtextarea`.
- Bugs of the Java libraries were not reproduced, e.g. `MultiplePageDialog` keeps a page open if it must not be closed.
- `FolderChooser`, `SidePane`, `Contour` and `JideOptionPane` have an own design, because FlatLaf has no delegates for them.
