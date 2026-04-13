pub mod accessibility;
pub mod adaptive;
pub mod animation_scheduler;
pub mod ansi;
pub mod aria;
pub mod backpressure;
pub mod buffer;
pub mod diff;
pub mod easing;
pub mod error_boundary;
pub mod focus;
pub mod guards;
pub mod i18n;
pub mod measurement;
pub mod middleware;
pub mod personality;
pub mod personality_presets;
pub mod plugin;
pub mod render_context;
pub mod resize_observer;
pub mod screen;
pub mod style_provider;
pub mod stylesheet;
pub mod stylesheet_loader;
pub mod terminal_caps;
pub mod terminal_detect;
pub mod types;
pub mod unicode;
pub mod wasm_tokenizer;
pub mod web_renderer;

pub use accessibility::{
    announce, contrast_ratio, detect_accessibility, meets_contrast, relative_luminance,
    AccessibilityOptions,
};
pub use adaptive::{
    adaptive_border, adaptive_char, best_color_depth, best_image_protocol, best_keyboard_protocol,
    create_adaptive_config, enable_kitty_keyboard, enable_sync_output, AdaptiveConfig,
    AdaptiveImageProtocol, ClipboardMethod, ColorDepth, KeyboardProtocol,
};
pub use aria::*;
pub use backpressure::{BackpressureOptions, BackpressureStrategy, OutputBuffer};
pub use i18n::{
    en_locale, format_number, get_locale, get_registered_locales, plural, plural_ar, plural_en,
    plural_fr, plural_ja, plural_ru, register_locale, t, Locale, NumberFormat, PluralCategory,
    TextDirection,
};
pub use measurement::{get_boundingBox, get_height, get_width, hit_test, BoundingBox};
pub use personality::{
    create_personality, default_personality, hacker_preset, merge_personality, minimal_preset,
    playful_preset, PersonalityAnimation, PersonalityBorders, PersonalityInteraction,
    PersonalityTypography, StormPersonality,
};
pub use personality_presets::{get_preset, list_presets};
pub use resize_observer::{notify_resize_observers, ResizeObserver, ResizeObserverEntry};
pub use terminal_caps::{
    best_image_protocol_detailed, detect_image_caps, ImageProtocol as TerminalImageProtocol,
    TerminalImageCaps,
};
pub use terminal_detect::{detect_terminal, terminal_info, TerminalCapabilities};
pub use web_renderer::{WebRenderer, WebRendererOptions};
pub use stylesheet::{StyleSheet, StyleRule, create_style_sheet};
pub use style_provider::{StyleProvider, use_styles};
pub use stylesheet_loader::{parse_storm_css, create_style_sheet_loader, ParsedStyleSheet, StyleSheetLoaderOptions};
