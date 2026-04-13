//! Default Storm color palette.

use super::*;

pub fn default_colors() -> StormColors {
    StormColors {
        brand: BrandColors {
            primary: "#82AAFF".to_string(),
            light: "#A8C8FF".to_string(),
            glow: "#5A8AE0".to_string(),
        },
        text: TextColors {
            primary: "#D4D4D4".to_string(),
            secondary: "#808080".to_string(),
            dim: "#505050".to_string(),
            disabled: "#333333".to_string(),
        },
        surface: SurfaceColors {
            base: "#0A0A0A".to_string(),
            raised: "#141414".to_string(),
            overlay: "#1C1C1C".to_string(),
            highlight: "#242424".to_string(),
        },
        divider: "#1E1E1E".to_string(),
        success: "#34D399".to_string(),
        warning: "#FBBF24".to_string(),
        error: "#F87171".to_string(),
        info: "#7AA2F7".to_string(),
        system: SystemColors {
            text: "#505050".to_string(),
        },
        user: UserColors {
            symbol: "#D4D4D4".to_string(),
        },
        assistant: AssistantColors {
            symbol: "#82AAFF".to_string(),
        },
        thinking: ThinkingColors {
            symbol: "#82AAFF".to_string(),
            shimmer: "#A8C8FF".to_string(),
        },
        tool: ToolColors {
            running: "#82AAFF".to_string(),
            completed: "#34D399".to_string(),
            failed: "#F87171".to_string(),
            pending: "#505050".to_string(),
            cancelled: "#333333".to_string(),
        },
        approval: ApprovalColors {
            approve: "#34D399".to_string(),
            deny: "#F87171".to_string(),
            always: "#FBBF24".to_string(),
            header: "#D4D4D4".to_string(),
            border: "#1E1E1E".to_string(),
        },
        input: InputColors {
            border: "#1E1E1E".to_string(),
            border_active: "#82AAFF".to_string(),
            prompt: "#82AAFF".to_string(),
        },
        diff: DiffColors {
            added: "#34D399".to_string(),
            removed: "#F87171".to_string(),
            added_bg: "#0d2818".to_string(),
            removed_bg: "#2d0f0f".to_string(),
        },
        syntax: SyntaxColors {
            keyword: "#C792EA".to_string(),
            string: "#C3E88D".to_string(),
            number: "#F78C6C".to_string(),
            function: "#82AAFF".to_string(),
            r#type: "#FFCB6B".to_string(),
            comment: "#5C6370".to_string(),
            operator: "#89DDFF".to_string(),
        },
    }
}
