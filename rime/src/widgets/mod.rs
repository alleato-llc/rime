//! The reusable visual vocabulary — one primitive per file. Screens import these
//! and the style functions in [`crate::theme`] instead of re-deriving padding,
//! radius, and color at every call site.
//!
//! Every primitive is generic over the message type `M`, returns an
//! `iced::Element` (or a concrete builder when callers need to chain), holds no
//! state, and reads its colors from [`crate::theme::tokens`] — never a hardcoded
//! color. See `COMPONENTS.md` for the contract a new primitive must meet.

mod autocomplete;
mod banner;
mod bars;
mod bit_grid;
pub mod board;
pub mod button;
mod card;
pub mod chart;
mod checkbox;
pub mod checkerboard;
pub mod child_window;
pub mod code_editor;
mod color_field;
mod context_menu;
pub mod date_picker;
mod dialog;
mod disclosure;
mod edge;
mod empty_state;
mod field;
pub mod filmstrip;
mod form;
pub mod graph;
pub mod grid;
mod header;
mod hex_view;
pub mod image_view;
mod input;
mod level_meter;
pub mod menu;
mod meter;
mod modal;
mod path_field;
mod pill;
mod popover;
mod rename;
mod scroll;
mod section;
mod secure_input;
mod segmented;
mod select;
mod settings;
mod shell;
mod shortcut;
mod slider;
pub mod spectrogram;
pub mod split;
mod stat;
mod status_bar;
mod stepper;
pub mod table;
mod tabs;
pub mod title_bar;
mod toggle;
mod tooltip;
pub mod transport;
pub mod trimmed;
mod waveform;

pub use autocomplete::{autocomplete_field, suggestion_list, Suggestion};
pub use banner::{banner, notice, Tone};
pub use bars::bars;
pub use bit_grid::{bit_grid, BitBand};
pub use board::{board, Board, Edit as BoardEdit, Placement};
pub use card::card;
pub use chart::{line_chart, sparkline, LineChart, Series, SparkSeries, Sparkline};
pub use checkbox::checkbox;
pub use checkerboard::{checkerboard, checkerboard_sized};
pub use child_window::{child_window, ChildWindow};
pub use code_editor::{code_editor, CodeEditor};
pub use color_field::color_field;
pub use context_menu::{context_menu, context_menu_in};
pub use date_picker::{calendar, date_field, Ymd};
pub use dialog::dialog;
pub use disclosure::{disclosure, Disclosure};
pub use edge::{edged, Surface};
pub use empty_state::{empty_state, EmptyState};
pub use field::labeled;
pub use filmstrip::{filmstrip, filmstrip_with, Item as FilmstripItem, State as FilmstripState};
pub use form::{
    form_group, form_row, form_row_disabled, form_switch, CONTROL_WIDTH as FORM_CONTROL_WIDTH,
};
pub use graph::{graph, Graph};
pub use grid::{
    grid, CellAlign, Grid, GridCell, Metrics as GridMetrics, Selection as GridSelection,
};
pub use header::header_row;
pub use hex_view::hex_view;
pub use image_view::{
    image_view, image_view_actual_size, image_view_fitted, Rgba, Scaling, Texture,
};
pub use input::{text_field, TextField};
pub use level_meter::{level_meters, Level};
pub use menu::{menu_bar, menu_bar_with_trailing, Item as MenuItem, Menu};
pub use meter::meter;
pub use modal::{modal, modal_sized};
pub use path_field::path_field;
pub use pill::pill;
pub use popover::{popover, resize_edges, ResizeEdge};
pub use rename::{rename_bar, rename_field_id};
pub use scroll::{scroll, Scroll};
pub use section::{caption, section};
pub use secure_input::{secure_input, SecretHandle, SecureInput, SECRET_CAPACITY};
pub use segmented::segmented;
pub use select::{select, Select};
pub use settings::settings;
pub use shell::{title_strip, window_shell};
pub use shortcut::shortcut_row;
pub use slider::slider;
pub use split::{split, Axis, Fixed, Split};
pub use stat::stat;
pub use status_bar::{status_bar, status_bar_content};
pub use stepper::stepper;
pub use table::{table, ColumnWidth, Table, TableColumn, TableMetrics};
pub use tabs::{reorder_slice, tabs, Reorder, Tab, TabBarStyle, TAB_BAR_HEIGHT};
pub use title_bar::{title_bar, IconPlace, TitleBar};
pub use toggle::toggle;
pub use tooltip::{tooltip, Position as TooltipPosition};
pub use transport::{
    buttons as transport_buttons, player, seek_bar, transport, volume_control,
    Controls as TransportControls, Readout,
};
pub use trimmed::{trimmed, Trimmed};
pub use waveform::waveform;
