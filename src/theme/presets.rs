//! Theme presets — pre-built color palettes.

use super::StormColors;

pub fn arctic_colors() -> StormColors {
    StormColors {
        brand: super::BrandColors {
            primary: "#5CB8C8".into(),
            light: "#8AD0D8".into(),
            glow: "#4A94A0".into(),
        },
        text: super::TextColors {
            primary: "#D8DEE9".into(),
            secondary: "#B0B8C8".into(),
            dim: "#616E88".into(),
            disabled: "#4C566A".into(),
        },
        surface: super::SurfaceColors {
            base: "#1C2028".into(),
            raised: "#2A3040".into(),
            overlay: "#384050".into(),
            highlight: "#4C566A".into(),
        },
        divider: "#2A3040".into(),
        success: "#7EC9A8".into(),
        warning: "#EBCB8B".into(),
        error: "#BF616A".into(),
        info: "#81A1C1".into(),
        system: super::SystemColors {
            text: "#616E88".into(),
        },
        user: super::UserColors {
            symbol: "#5CB8C8".into(),
        },
        assistant: super::AssistantColors {
            symbol: "#7EC9A8".into(),
        },
        thinking: super::ThinkingColors {
            symbol: "#5CB8C8".into(),
            shimmer: "#8AD0D8".into(),
        },
        tool: super::ToolColors {
            running: "#5CB8C8".into(),
            completed: "#7EC9A8".into(),
            failed: "#BF616A".into(),
            pending: "#B0B8C8".into(),
            cancelled: "#616E88".into(),
        },
        approval: super::ApprovalColors {
            approve: "#7EC9A8".into(),
            deny: "#BF616A".into(),
            always: "#EBCB8B".into(),
            header: "#D8DEE9".into(),
            border: "#2A3040".into(),
        },
        input: super::InputColors {
            border: "#2A3040".into(),
            border_active: "#5CB8C8".into(),
            prompt: "#5CB8C8".into(),
        },
        diff: super::DiffColors {
            added: "#7EC9A8".into(),
            removed: "#BF616A".into(),
            added_bg: "#142820".into(),
            removed_bg: "#2E1A1A".into(),
        },
        syntax: super::SyntaxColors {
            keyword: "#5CB8C8".into(),
            string: "#7EC9A8".into(),
            number: "#EBCB8B".into(),
            function: "#D8DEE9".into(),
            r#type: "#81A1C1".into(),
            comment: "#616E88".into(),
            operator: "#BF616A".into(),
        },
    }
}

pub fn midnight_colors() -> StormColors {
    StormColors {
        brand: super::BrandColors {
            primary: "#6B9EF0".into(),
            light: "#90B8F4".into(),
            glow: "#4878C0".into(),
        },
        text: super::TextColors {
            primary: "#A9B1D6".into(),
            secondary: "#787C99".into(),
            dim: "#565F89".into(),
            disabled: "#414868".into(),
        },
        surface: super::SurfaceColors {
            base: "#12141E".into(),
            raised: "#1E2234".into(),
            overlay: "#2C3350".into(),
            highlight: "#414868".into(),
        },
        divider: "#1E2234".into(),
        success: "#9ECE6A".into(),
        warning: "#E0AF68".into(),
        error: "#E8657A".into(),
        info: "#BB9AF7".into(),
        system: super::SystemColors {
            text: "#565F89".into(),
        },
        user: super::UserColors {
            symbol: "#6B9EF0".into(),
        },
        assistant: super::AssistantColors {
            symbol: "#9ECE6A".into(),
        },
        thinking: super::ThinkingColors {
            symbol: "#6B9EF0".into(),
            shimmer: "#90B8F4".into(),
        },
        tool: super::ToolColors {
            running: "#6B9EF0".into(),
            completed: "#9ECE6A".into(),
            failed: "#E8657A".into(),
            pending: "#787C99".into(),
            cancelled: "#565F89".into(),
        },
        approval: super::ApprovalColors {
            approve: "#9ECE6A".into(),
            deny: "#E8657A".into(),
            always: "#E0AF68".into(),
            header: "#A9B1D6".into(),
            border: "#1E2234".into(),
        },
        input: super::InputColors {
            border: "#1E2234".into(),
            border_active: "#6B9EF0".into(),
            prompt: "#6B9EF0".into(),
        },
        diff: super::DiffColors {
            added: "#9ECE6A".into(),
            removed: "#E8657A".into(),
            added_bg: "#141E14".into(),
            removed_bg: "#241418".into(),
        },
        syntax: super::SyntaxColors {
            keyword: "#6B9EF0".into(),
            string: "#9ECE6A".into(),
            number: "#E0AF68".into(),
            function: "#A9B1D6".into(),
            r#type: "#BB9AF7".into(),
            comment: "#565F89".into(),
            operator: "#E8657A".into(),
        },
    }
}

pub fn ember_colors() -> StormColors {
    StormColors {
        brand: super::BrandColors {
            primary: "#6EB0A0".into(),
            light: "#90C8B8".into(),
            glow: "#588E80".into(),
        },
        text: super::TextColors {
            primary: "#EBDBB2".into(),
            secondary: "#BDAE93".into(),
            dim: "#928374".into(),
            disabled: "#665C54".into(),
        },
        surface: super::SurfaceColors {
            base: "#1E1C18".into(),
            raised: "#302C24".into(),
            overlay: "#443E34".into(),
            highlight: "#665C54".into(),
        },
        divider: "#302C24".into(),
        success: "#A0C840".into(),
        warning: "#FABD2F".into(),
        error: "#FB4934".into(),
        info: "#D3869B".into(),
        system: super::SystemColors {
            text: "#928374".into(),
        },
        user: super::UserColors {
            symbol: "#6EB0A0".into(),
        },
        assistant: super::AssistantColors {
            symbol: "#A0C840".into(),
        },
        thinking: super::ThinkingColors {
            symbol: "#6EB0A0".into(),
            shimmer: "#90C8B8".into(),
        },
        tool: super::ToolColors {
            running: "#6EB0A0".into(),
            completed: "#A0C840".into(),
            failed: "#FB4934".into(),
            pending: "#BDAE93".into(),
            cancelled: "#928374".into(),
        },
        approval: super::ApprovalColors {
            approve: "#A0C840".into(),
            deny: "#FB4934".into(),
            always: "#FABD2F".into(),
            header: "#EBDBB2".into(),
            border: "#302C24".into(),
        },
        input: super::InputColors {
            border: "#302C24".into(),
            border_active: "#6EB0A0".into(),
            prompt: "#6EB0A0".into(),
        },
        diff: super::DiffColors {
            added: "#A0C840".into(),
            removed: "#FB4934".into(),
            added_bg: "#1A2410".into(),
            removed_bg: "#2A1410".into(),
        },
        syntax: super::SyntaxColors {
            keyword: "#6EB0A0".into(),
            string: "#A0C840".into(),
            number: "#FABD2F".into(),
            function: "#EBDBB2".into(),
            r#type: "#D3869B".into(),
            comment: "#928374".into(),
            operator: "#FB4934".into(),
        },
    }
}

pub fn mist_colors() -> StormColors {
    StormColors {
        brand: super::BrandColors {
            primary: "#78B0E8".into(),
            light: "#A0C8F0".into(),
            glow: "#5888B8".into(),
        },
        text: super::TextColors {
            primary: "#CDD6F4".into(),
            secondary: "#BAC2DE".into(),
            dim: "#A6ADC8".into(),
            disabled: "#585B70".into(),
        },
        surface: super::SurfaceColors {
            base: "#181824".into(),
            raised: "#282840".into(),
            overlay: "#3C3C54".into(),
            highlight: "#585B70".into(),
        },
        divider: "#282840".into(),
        success: "#A6E3A1".into(),
        warning: "#E8C870".into(),
        error: "#F38BA8".into(),
        info: "#A090D8".into(),
        system: super::SystemColors {
            text: "#A6ADC8".into(),
        },
        user: super::UserColors {
            symbol: "#78B0E8".into(),
        },
        assistant: super::AssistantColors {
            symbol: "#A6E3A1".into(),
        },
        thinking: super::ThinkingColors {
            symbol: "#78B0E8".into(),
            shimmer: "#A0C8F0".into(),
        },
        tool: super::ToolColors {
            running: "#78B0E8".into(),
            completed: "#A6E3A1".into(),
            failed: "#F38BA8".into(),
            pending: "#BAC2DE".into(),
            cancelled: "#A6ADC8".into(),
        },
        approval: super::ApprovalColors {
            approve: "#A6E3A1".into(),
            deny: "#F38BA8".into(),
            always: "#E8C870".into(),
            header: "#CDD6F4".into(),
            border: "#282840".into(),
        },
        input: super::InputColors {
            border: "#282840".into(),
            border_active: "#78B0E8".into(),
            prompt: "#78B0E8".into(),
        },
        diff: super::DiffColors {
            added: "#A6E3A1".into(),
            removed: "#F38BA8".into(),
            added_bg: "#142418".into(),
            removed_bg: "#281820".into(),
        },
        syntax: super::SyntaxColors {
            keyword: "#78B0E8".into(),
            string: "#A6E3A1".into(),
            number: "#E8C870".into(),
            function: "#CDD6F4".into(),
            r#type: "#A090D8".into(),
            comment: "#A6ADC8".into(),
            operator: "#F38BA8".into(),
        },
    }
}

pub fn voltage_colors() -> StormColors {
    StormColors {
        brand: super::BrandColors {
            primary: "#A080E8".into(),
            light: "#BCA0F0".into(),
            glow: "#7860B8".into(),
        },
        text: super::TextColors {
            primary: "#F8F8F2".into(),
            secondary: "#BFBFBF".into(),
            dim: "#6272A4".into(),
            disabled: "#424450".into(),
        },
        surface: super::SurfaceColors {
            base: "#1A1C28".into(),
            raised: "#30324A".into(),
            overlay: "#3C3E50".into(),
            highlight: "#343746".into(),
        },
        divider: "#30324A".into(),
        success: "#40E890".into(),
        warning: "#F1FA8C".into(),
        error: "#F04060".into(),
        info: "#8BE9FD".into(),
        system: super::SystemColors {
            text: "#6272A4".into(),
        },
        user: super::UserColors {
            symbol: "#A080E8".into(),
        },
        assistant: super::AssistantColors {
            symbol: "#40E890".into(),
        },
        thinking: super::ThinkingColors {
            symbol: "#A080E8".into(),
            shimmer: "#BCA0F0".into(),
        },
        tool: super::ToolColors {
            running: "#A080E8".into(),
            completed: "#40E890".into(),
            failed: "#F04060".into(),
            pending: "#BFBFBF".into(),
            cancelled: "#6272A4".into(),
        },
        approval: super::ApprovalColors {
            approve: "#40E890".into(),
            deny: "#F04060".into(),
            always: "#F1FA8C".into(),
            header: "#F8F8F2".into(),
            border: "#30324A".into(),
        },
        input: super::InputColors {
            border: "#30324A".into(),
            border_active: "#A080E8".into(),
            prompt: "#A080E8".into(),
        },
        diff: super::DiffColors {
            added: "#40E890".into(),
            removed: "#F04060".into(),
            added_bg: "#102818".into(),
            removed_bg: "#281014".into(),
        },
        syntax: super::SyntaxColors {
            keyword: "#A080E8".into(),
            string: "#40E890".into(),
            number: "#F1FA8C".into(),
            function: "#F8F8F2".into(),
            r#type: "#8BE9FD".into(),
            comment: "#6272A4".into(),
            operator: "#F04060".into(),
        },
    }
}

pub fn dusk_colors() -> StormColors {
    StormColors {
        brand: super::BrandColors {
            primary: "#B898D8".into(),
            light: "#D0B8E8".into(),
            glow: "#9070B0".into(),
        },
        text: super::TextColors {
            primary: "#E0DEF4".into(),
            secondary: "#908CAA".into(),
            dim: "#6E6A86".into(),
            disabled: "#403D52".into(),
        },
        surface: super::SurfaceColors {
            base: "#14121E".into(),
            raised: "#1C1A2A".into(),
            overlay: "#242034".into(),
            highlight: "#403D52".into(),
        },
        divider: "#1C1A2A".into(),
        success: "#80C0B8".into(),
        warning: "#D8A870".into(),
        error: "#EB6F92".into(),
        info: "#31748F".into(),
        system: super::SystemColors {
            text: "#6E6A86".into(),
        },
        user: super::UserColors {
            symbol: "#B898D8".into(),
        },
        assistant: super::AssistantColors {
            symbol: "#80C0B8".into(),
        },
        thinking: super::ThinkingColors {
            symbol: "#B898D8".into(),
            shimmer: "#D0B8E8".into(),
        },
        tool: super::ToolColors {
            running: "#B898D8".into(),
            completed: "#80C0B8".into(),
            failed: "#EB6F92".into(),
            pending: "#908CAA".into(),
            cancelled: "#6E6A86".into(),
        },
        approval: super::ApprovalColors {
            approve: "#80C0B8".into(),
            deny: "#EB6F92".into(),
            always: "#D8A870".into(),
            header: "#E0DEF4".into(),
            border: "#1C1A2A".into(),
        },
        input: super::InputColors {
            border: "#1C1A2A".into(),
            border_active: "#B898D8".into(),
            prompt: "#B898D8".into(),
        },
        diff: super::DiffColors {
            added: "#80C0B8".into(),
            removed: "#EB6F92".into(),
            added_bg: "#141E1C".into(),
            removed_bg: "#24141C".into(),
        },
        syntax: super::SyntaxColors {
            keyword: "#B898D8".into(),
            string: "#80C0B8".into(),
            number: "#D8A870".into(),
            function: "#E0DEF4".into(),
            r#type: "#31748F".into(),
            comment: "#6E6A86".into(),
            operator: "#EB6F92".into(),
        },
    }
}

pub fn horizon_colors() -> StormColors {
    StormColors {
        brand: super::BrandColors {
            primary: "#2890C8".into(),
            light: "#58B0D8".into(),
            glow: "#1C6898".into(),
        },
        text: super::TextColors {
            primary: "#839496".into(),
            secondary: "#657B83".into(),
            dim: "#586E75".into(),
            disabled: "#073642".into(),
        },
        surface: super::SurfaceColors {
            base: "#001E28".into(),
            raised: "#042E38".into(),
            overlay: "#083E4C".into(),
            highlight: "#0A5264".into(),
        },
        divider: "#042E38".into(),
        success: "#68A828".into(),
        warning: "#C89830".into(),
        error: "#DC322F".into(),
        info: "#2AA198".into(),
        system: super::SystemColors {
            text: "#586E75".into(),
        },
        user: super::UserColors {
            symbol: "#2890C8".into(),
        },
        assistant: super::AssistantColors {
            symbol: "#68A828".into(),
        },
        thinking: super::ThinkingColors {
            symbol: "#2890C8".into(),
            shimmer: "#58B0D8".into(),
        },
        tool: super::ToolColors {
            running: "#2890C8".into(),
            completed: "#68A828".into(),
            failed: "#DC322F".into(),
            pending: "#657B83".into(),
            cancelled: "#586E75".into(),
        },
        approval: super::ApprovalColors {
            approve: "#68A828".into(),
            deny: "#DC322F".into(),
            always: "#C89830".into(),
            header: "#839496".into(),
            border: "#042E38".into(),
        },
        input: super::InputColors {
            border: "#042E38".into(),
            border_active: "#2890C8".into(),
            prompt: "#2890C8".into(),
        },
        diff: super::DiffColors {
            added: "#68A828".into(),
            removed: "#DC322F".into(),
            added_bg: "#081E08".into(),
            removed_bg: "#240808".into(),
        },
        syntax: super::SyntaxColors {
            keyword: "#2890C8".into(),
            string: "#68A828".into(),
            number: "#C89830".into(),
            function: "#839496".into(),
            r#type: "#2AA198".into(),
            comment: "#586E75".into(),
            operator: "#DC322F".into(),
        },
    }
}

pub fn neon_colors() -> StormColors {
    StormColors {
        brand: super::BrandColors {
            primary: "#FFB800".into(),
            light: "#FFD000".into(),
            glow: "#CC9200".into(),
        },
        text: super::TextColors {
            primary: "#F0E0C8".into(),
            secondary: "#C8B8A0".into(),
            dim: "#8A7A60".into(),
            disabled: "#504030".into(),
        },
        surface: super::SurfaceColors {
            base: "#1A1510".into(),
            raised: "#241E16".into(),
            overlay: "#302820".into(),
            highlight: "#3A3020".into(),
        },
        divider: "#504030".into(),
        success: "#A0D060".into(),
        warning: "#FFB800".into(),
        error: "#FF4040".into(),
        info: "#60C0D0".into(),
        system: super::SystemColors {
            text: "#8A7A60".into(),
        },
        user: super::UserColors {
            symbol: "#FFB800".into(),
        },
        assistant: super::AssistantColors {
            symbol: "#A0D060".into(),
        },
        thinking: super::ThinkingColors {
            symbol: "#FFB800".into(),
            shimmer: "#FFD000".into(),
        },
        tool: super::ToolColors {
            running: "#FFB800".into(),
            completed: "#A0D060".into(),
            failed: "#FF4040".into(),
            pending: "#C8B8A0".into(),
            cancelled: "#8A7A60".into(),
        },
        approval: super::ApprovalColors {
            approve: "#A0D060".into(),
            deny: "#FF4040".into(),
            always: "#FFB800".into(),
            header: "#F0E0C8".into(),
            border: "#504030".into(),
        },
        input: super::InputColors {
            border: "#504030".into(),
            border_active: "#FFB800".into(),
            prompt: "#FFB800".into(),
        },
        diff: super::DiffColors {
            added: "#A0D060".into(),
            removed: "#FF4040".into(),
            added_bg: "#1A2810".into(),
            removed_bg: "#2A1010".into(),
        },
        syntax: super::SyntaxColors {
            keyword: "#FFB800".into(),
            string: "#A0D060".into(),
            number: "#FFD000".into(),
            function: "#F0E0C8".into(),
            r#type: "#60C0D0".into(),
            comment: "#8A7A60".into(),
            operator: "#FF4040".into(),
        },
    }
}

pub fn calm_colors() -> StormColors {
    StormColors {
        brand: super::BrandColors {
            primary: "#C49848".into(),
            light: "#D4A858".into(),
            glow: "#A07830".into(),
        },
        text: super::TextColors {
            primary: "#D0C0A8".into(),
            secondary: "#A09080".into(),
            dim: "#6A5E50".into(),
            disabled: "#403828".into(),
        },
        surface: super::SurfaceColors {
            base: "#1E1A15".into(),
            raised: "#262018".into(),
            overlay: "#302820".into(),
            highlight: "#352D22".into(),
        },
        divider: "#403828".into(),
        success: "#7A9A50".into(),
        warning: "#C49848".into(),
        error: "#B85050".into(),
        info: "#6090A0".into(),
        system: super::SystemColors {
            text: "#6A5E50".into(),
        },
        user: super::UserColors {
            symbol: "#C49848".into(),
        },
        assistant: super::AssistantColors {
            symbol: "#7A9A50".into(),
        },
        thinking: super::ThinkingColors {
            symbol: "#C49848".into(),
            shimmer: "#D4A858".into(),
        },
        tool: super::ToolColors {
            running: "#C49848".into(),
            completed: "#7A9A50".into(),
            failed: "#B85050".into(),
            pending: "#A09080".into(),
            cancelled: "#6A5E50".into(),
        },
        approval: super::ApprovalColors {
            approve: "#7A9A50".into(),
            deny: "#B85050".into(),
            always: "#C49848".into(),
            header: "#D0C0A8".into(),
            border: "#6A5E50".into(),
        },
        input: super::InputColors {
            border: "#403828".into(),
            border_active: "#C49848".into(),
            prompt: "#C49848".into(),
        },
        diff: super::DiffColors {
            added: "#7A9A50".into(),
            removed: "#B85050".into(),
            added_bg: "#182010".into(),
            removed_bg: "#241414".into(),
        },
        syntax: super::SyntaxColors {
            keyword: "#C49848".into(),
            string: "#7A9A50".into(),
            number: "#D4A858".into(),
            function: "#D0C0A8".into(),
            r#type: "#6090A0".into(),
            comment: "#6A5E50".into(),
            operator: "#B85050".into(),
        },
    }
}

pub fn high_contrast_colors() -> StormColors {
    StormColors {
        brand: super::BrandColors {
            primary: "#FFFFFF".into(),
            light: "#FFFFFF".into(),
            glow: "#FFFFFF".into(),
        },
        text: super::TextColors {
            primary: "#FFFFFF".into(),
            secondary: "#CCCCCC".into(),
            dim: "#999999".into(),
            disabled: "#666666".into(),
        },
        surface: super::SurfaceColors {
            base: "#000000".into(),
            raised: "#0A0800".into(),
            overlay: "#141000".into(),
            highlight: "#282000".into(),
        },
        divider: "#999999".into(),
        success: "#88FF44".into(),
        warning: "#FFCC00".into(),
        error: "#FF4444".into(),
        info: "#44DDEE".into(),
        system: super::SystemColors {
            text: "#999999".into(),
        },
        user: super::UserColors {
            symbol: "#FFFFFF".into(),
        },
        assistant: super::AssistantColors {
            symbol: "#88FF44".into(),
        },
        thinking: super::ThinkingColors {
            symbol: "#FFCC00".into(),
            shimmer: "#FFFFFF".into(),
        },
        tool: super::ToolColors {
            running: "#FFCC00".into(),
            completed: "#88FF44".into(),
            failed: "#FF4444".into(),
            pending: "#CCCCCC".into(),
            cancelled: "#666666".into(),
        },
        approval: super::ApprovalColors {
            approve: "#88FF44".into(),
            deny: "#FF4444".into(),
            always: "#FFCC00".into(),
            header: "#FFFFFF".into(),
            border: "#FFFFFF".into(),
        },
        input: super::InputColors {
            border: "#999999".into(),
            border_active: "#FFFFFF".into(),
            prompt: "#FFFFFF".into(),
        },
        diff: super::DiffColors {
            added: "#88FF44".into(),
            removed: "#FF4444".into(),
            added_bg: "#0A2200".into(),
            removed_bg: "#330000".into(),
        },
        syntax: super::SyntaxColors {
            keyword: "#FFFFFF".into(),
            string: "#88FF44".into(),
            number: "#FFCC00".into(),
            function: "#FFFFFF".into(),
            r#type: "#44DDEE".into(),
            comment: "#999999".into(),
            operator: "#FF4444".into(),
        },
    }
}

pub fn monochrome_colors() -> StormColors {
    StormColors {
        brand: super::BrandColors {
            primary: "#E0E0E0".into(),
            light: "#F0F0F0".into(),
            glow: "#F8F8F8".into(),
        },
        text: super::TextColors {
            primary: "#D4D4D4".into(),
            secondary: "#A0A0A0".into(),
            dim: "#707070".into(),
            disabled: "#505050".into(),
        },
        surface: super::SurfaceColors {
            base: "#0E0E0E".into(),
            raised: "#181818".into(),
            overlay: "#222222".into(),
            highlight: "#2E2E2E".into(),
        },
        divider: "#404040".into(),
        success: "#D4D4D4".into(),
        warning: "#A0A0A0".into(),
        error: "#E0E0E0".into(),
        info: "#B0B0B0".into(),
        system: super::SystemColors {
            text: "#707070".into(),
        },
        user: super::UserColors {
            symbol: "#E0E0E0".into(),
        },
        assistant: super::AssistantColors {
            symbol: "#D4D4D4".into(),
        },
        thinking: super::ThinkingColors {
            symbol: "#A0A0A0".into(),
            shimmer: "#F0F0F0".into(),
        },
        tool: super::ToolColors {
            running: "#C0C0C0".into(),
            completed: "#E0E0E0".into(),
            failed: "#A0A0A0".into(),
            pending: "#808080".into(),
            cancelled: "#606060".into(),
        },
        approval: super::ApprovalColors {
            approve: "#D4D4D4".into(),
            deny: "#A0A0A0".into(),
            always: "#C0C0C0".into(),
            header: "#E0E0E0".into(),
            border: "#707070".into(),
        },
        input: super::InputColors {
            border: "#505050".into(),
            border_active: "#E0E0E0".into(),
            prompt: "#D4D4D4".into(),
        },
        diff: super::DiffColors {
            added: "#D4D4D4".into(),
            removed: "#A0A0A0".into(),
            added_bg: "#1A1A1A".into(),
            removed_bg: "#2A2A2A".into(),
        },
        syntax: super::SyntaxColors {
            keyword: "#E0E0E0".into(),
            string: "#C0C0C0".into(),
            number: "#B0B0B0".into(),
            function: "#E0E0E0".into(),
            r#type: "#D4D4D4".into(),
            comment: "#707070".into(),
            operator: "#A0A0A0".into(),
        },
    }
}
