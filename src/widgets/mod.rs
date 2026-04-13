//! Widgets module - AI and dev focused components.

pub mod approval_prompt;
pub mod blink_dot;
pub mod command_block;
pub mod command_dropdown;
pub mod context_window;
pub mod cost_tracker;
pub mod message_bubble;
pub mod model_badge;
pub mod operation_tree;
pub mod performance_hud;
pub mod shimmer_text;
pub mod status_line;
pub mod streaming_text;
pub mod syntax_highlight;
pub mod token_stream;

pub use approval_prompt::ApprovalPrompt;
pub use blink_dot::BlinkDot;
pub use command_block::CommandBlock;
pub use command_dropdown::CommandDropdown;
pub use context_window::ContextWindow;
pub use cost_tracker::CostTracker;
pub use message_bubble::{MessageBubble, MessageRole};
pub use model_badge::{ModelBadge, ModelInfo};
pub use operation_tree::{OperationTree, TreeAction, TreeNode};
pub use performance_hud::{Metric, PerformanceHUD};
pub use shimmer_text::ShimmerText;
pub use status_line::{StatusLevel, StatusLine};
pub use streaming_text::{StreamingText, StreamingTextProps};
pub use syntax_highlight::{SyntaxHighlight, SyntaxLanguage};
pub use token_stream::TokenStream;
