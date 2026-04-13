//! RSX rendering - dispatches RsxNode trees to concrete component renders.

use super::node::RsxNode;

/// Render an RsxNode tree to a terminal string.
pub fn render_node(node: &RsxNode) -> String {
    match node.tag.as_str() {
        "__text" => render_text_node(node),
        "box" => render_box(node),
        "text" => render_text(node),
        "button" => render_button(node),
        "spacer" => render_spacer(node),
        "divider" => render_divider(node),
        "badge" => render_badge(node),
        "tag" => render_tag(node),
        "kbd" => render_kbd(node),
        "link" => render_link(node),
        "avatar" => render_avatar(node),
        "spinner" => render_spinner(node),
        "progressbar" | "progress_bar" => render_progress_bar(node),
        "checkbox" => render_checkbox(node),
        "switch" => render_switch(node),
        "gauge" => render_gauge(node),
        "modal" => render_modal(node),
        "tooltip" => render_tooltip(node),
        "alert" => render_alert(node),
        "card" => render_card(node),
        "heading" => render_heading(node),
        "paragraph" => render_paragraph(node),
        "newline" => "\n".to_string(),
        "glow_text" | "glowtext" => render_glow_text(node),
        "gradient" => render_gradient(node),
        "gradientborder" | "gradient_border" => render_gradient_border(node),
        "gradientprogress" | "gradient_progress" => render_gradient_progress(node),
        "shadow" => render_shadow(node),
        "transition" => render_transition(node),
        "revealtransition" | "reveal_transition" => render_reveal_transition(node),
        "animatepresence" | "animate_presence" => render_animate_presence(node),
        "digits" => render_digits(node),
        "image" => render_image(node),
        "diagram" => render_diagram(node),
        "canvas" => render_canvas(node),
        "table" => render_table(node),
        "tree" => render_tree(node),
        "select" => render_select(node),
        "tabs" => render_tabs(node),
        "accordion" => render_accordion(node),
        "collapsible" => render_collapsible(node),
        "stepper" => render_stepper(node),
        "toast" => render_toast(node),
        "form" => render_form(node),
        "menu" => render_menu(node),
        "sparkline" => render_sparkline(node),
        "barchart" | "bar_chart" => render_bar_chart(node),
        "linechart" | "line_chart" => render_line_chart(node),
        "histogram" => render_histogram(node),
        "heatmap" => render_heatmap(node),
        "areachart" | "area_chart" => render_area_chart(node),
        "scatterplot" | "scatter_plot" => render_scatter_plot(node),
        "richlog" | "rich_log" => render_rich_log(node),
        "timer" => render_timer(node),
        "stopwatch" => render_stopwatch(node),
        "welcome" => render_welcome(node),
        "focusgroup" | "focus_group" => render_focus_group(node),
        "overlay" => render_overlay(node),
        "virtuallist" | "virtual_list" => render_virtual_list(node),
        "selectinput" | "select_input" => render_select_input(node),
        "static" | "static_view" => render_static_view(node),
        "breadcrumb" => render_breadcrumb(node),
        "radiogroup" | "radio_group" => render_radio_group(node),
        "searchinput" | "search_input" => render_search_input(node),
        "maskedinput" | "masked_input" => render_masked_input(node),
        "listview" | "list_view" => render_list_view(node),
        "orderedlist" | "ordered_list" => render_ordered_list(node),
        "unorderedlist" | "unordered_list" => render_unordered_list(node),
        "definitionlist" | "definition_list" => render_definition_list(node),
        "pretty" => render_pretty(node),
        "datagrid" | "data_grid" => render_data_grid(node),
        "tabbedcontent" | "tabbed_content" => render_tabbed_content(node),
        "header" => render_header(node),
        "footer" => render_footer(node),
        "confirm" | "confirmdialog" | "confirm_dialog" => render_confirm_dialog(node),
        "keyboardhelp" | "keyboard_help" => render_keyboard_help(node),
        "inlinediff" | "inline_diff" => render_inline_diff(node),
        "diffview" | "diff_view" => render_diff_view(node),
        "markdown" => render_markdown(node),
        "markdownviewer" | "markdown_viewer" => render_markdown_viewer(node),
        "directorytree" | "directory_tree" => render_directory_tree(node),
        "filepicker" | "file_picker" => render_file_picker(node),
        "commandpalette" | "command_palette" => render_command_palette(node),
        "optionlist" | "option_list" => render_option_list(node),
        "selectionlist" | "selection_list" => render_selection_list(node),
        "chatinput" | "chat_input" => render_chat_input(node),
        "datepicker" | "date_picker" => render_date_picker(node),
        "calendar" => render_calendar(node),
        "commanddropdown" | "command_dropdown" => render_command_dropdown(node),
        "helppanel" | "help_panel" => render_help_panel(node),
        "statusmessage" | "status_message" => render_status_message(node),
        "loadingindicator" | "loading_indicator" => render_loading_indicator(node),
        "contentwitcher" | "content_switcher" => render_content_switcher(node),
        "paginator" => render_paginator(node),
        "approvprompt" | "approval_prompt" => render_approval_prompt(node),
        "blinkdot" | "blink_dot" => render_blink_dot(node),
        "commandblock" | "command_block" => render_command_block(node),
        "shimmertext" | "shimmer_text" => render_shimmer_text(node),
        "tokenstream" | "token_stream" => render_token_stream(node),
        "streamingtext" | "streaming_text" => render_streaming_text(node),
        "contextwindow" | "context_window" => render_context_window(node),
        "costtracker" | "cost_tracker" => render_cost_tracker(node),
        "performancehud" | "performance_hud" => render_performance_hud(node),
        "syntaxhighlight" | "syntax_highlight" => render_syntax_highlight(node),
        "statusline" | "status_line" => render_status_line(node),
        "messagebubble" | "message_bubble" => render_message_bubble(node),
        "modelbadge" | "model_badge" => render_model_badge(node),
        "operationtree" | "operation_tree" => render_operation_tree(node),
        "textinput" | "text_input" => render_text_input(node),
        "textarea" | "text_area" => render_text_area(node),
        _ => render_fallback(node),
    }
}

fn child_render(children: &[RsxNode]) -> String {
    child_render_dir(children, "column")
}

fn child_render_dir(children: &[RsxNode], direction: &str) -> String {
    if children.is_empty() {
        return String::new();
    }

    let rendered: Vec<String> = children.iter().map(|c| render_node(c)).collect();

    if direction == "row" {
        return rendered.join(" ");
    }

    let mut lines: Vec<String> = Vec::new();
    let mut inline_buf = String::new();

    for (i, child) in children.iter().enumerate() {
        let text = &rendered[i];
        let is_inline = is_inline_element(child, text);

        if is_inline {
            inline_buf.push_str(text);
        } else {
            if !inline_buf.is_empty() {
                lines.push(std::mem::take(&mut inline_buf));
            }
            lines.push(text.clone());
        }
    }
    if !inline_buf.is_empty() {
        lines.push(std::mem::take(&mut inline_buf));
    }

    lines.join("\n")
}

fn is_inline_element(node: &RsxNode, _rendered: &str) -> bool {
    if node.tag == "__text" || node.tag == "#text" {
        return true;
    }
    if node.tag == "text" {
        if let Some(ref t) = node.text {
            if t.trim().is_empty() && !t.is_empty() {
                return true;
            }
        }
        let all_whitespace_text = node.children.iter().all(|c| {
            c.tag == "__text"
                && c.text
                    .as_ref()
                    .map_or(false, |t| t.trim().is_empty() && !t.is_empty())
        });
        if all_whitespace_text && !node.children.is_empty() {
            return true;
        }
    }
    if node.tag == "kbd" || node.tag == "badge" || node.tag == "tag" || node.tag == "avatar" {
        return true;
    }
    false
}

fn text_or_children(node: &RsxNode) -> String {
    if let Some(ref t) = node.text {
        t.clone()
    } else {
        child_render(&node.children)
    }
}

fn render_text_node(node: &RsxNode) -> String {
    node.text.clone().unwrap_or_default()
}

fn render_box(node: &RsxNode) -> String {
    let title = node.get_prop("title").unwrap_or("");
    let border = node.has_prop("border");
    let direction = node
        .get_prop("flexDirection")
        .or_else(|| node.get_prop("direction"))
        .unwrap_or("column");
    let gap = node
        .get_prop("gap")
        .and_then(|g| g.parse::<usize>().ok())
        .unwrap_or(0);
    let padding_x = node
        .get_prop("paddingX")
        .or_else(|| node.get_prop("paddingx"))
        .and_then(|p| p.parse::<usize>().ok())
        .unwrap_or(0);
    let padding_y = node
        .get_prop("paddingY")
        .or_else(|| node.get_prop("paddingy"))
        .and_then(|p| p.parse::<usize>().ok())
        .unwrap_or(0);

    let content = if direction == "row" {
        child_render_row(&node.children, gap)
    } else {
        child_render(&node.children)
    };

    let content = if padding_y > 0 {
        format!(
            "{}{}{}",
            "\n".repeat(padding_y),
            content,
            "\n".repeat(padding_y)
        )
    } else {
        content
    };

    let content = if padding_x > 0 {
        let pad = " ".repeat(padding_x);
        content
            .lines()
            .map(|l| format!("{}{}", pad, l))
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        content
    };

    if border {
        let w = content
            .lines()
            .map(|l| l.chars().count())
            .max()
            .unwrap_or(0)
            .max(title.len());
        let top = if title.is_empty() {
            format!("┌{}┐", "─".repeat(w + 2))
        } else {
            format!(
                "┌ {} {}┐",
                title,
                "─".repeat(w.saturating_sub(title.len() + 1))
            )
        };
        let bottom = format!("└{}┘", "─".repeat(w + 2));
        let inner: String = content
            .lines()
            .map(|l| format!("│ {:<width$} │", l, width = w))
            .collect::<Vec<_>>()
            .join("\n");
        format!("{}\n{}\n{}", top, inner, bottom)
    } else if !title.is_empty() {
        format!("{}\n{}", title, content)
    } else {
        content
    }
}

fn child_render_row(children: &[RsxNode], gap: usize) -> String {
    let rendered: Vec<String> = children
        .iter()
        .map(|c| render_node(c))
        .filter(|s| !s.is_empty())
        .collect();

    if gap > 0 {
        rendered.join(&" ".repeat(gap))
    } else {
        rendered.join(" ")
    }
}

fn render_text(node: &RsxNode) -> String {
    let content = text_or_children(node);
    let has_attrs = node.has_prop("bold")
        || node.has_prop("italic")
        || node.has_prop("underline")
        || node.has_prop("dim")
        || node.get_prop("color").is_some();
    if !has_attrs {
        return content;
    }
    let mut s = String::new();
    if node.has_prop("bold") {
        s.push_str("\x1b[1m");
    }
    if node.has_prop("italic") {
        s.push_str("\x1b[3m");
    }
    if node.has_prop("underline") {
        s.push_str("\x1b[4m");
    }
    if node.has_prop("dim") {
        s.push_str("\x1b[2m");
    }
    if let Some(color) = node.get_prop("color") {
        s.push_str(&ansi_color(color));
    }
    s.push_str(&content);
    s.push_str("\x1b[0m");
    s
}

fn render_button(node: &RsxNode) -> String {
    let label = text_or_children(node);
    let focused = node.has_prop("focused");
    let disabled = node.has_prop("disabled");
    let variant = node.get_prop("variant").unwrap_or("default");
    if disabled {
        format!("\x1b[2m[{}]\x1b[0m", label)
    } else if focused {
        format!("\x1b[7m[{}]\x1b[0m", label)
    } else if variant == "primary" {
        format!("\x1b[1m[{}]\x1b[0m", label)
    } else {
        format!("[{}]", label)
    }
}

fn render_spacer(_node: &RsxNode) -> String {
    String::new()
}

fn render_divider(node: &RsxNode) -> String {
    let style = node.get_prop("style").unwrap_or("solid");
    let width = node.get_prop_parsed::<usize>("width").unwrap_or(40);
    let ch = match style {
        "dashed" => "╌",
        "dotted" => "┄",
        "double" => "═",
        _ => "─",
    };
    ch.repeat(width)
}

fn render_badge(node: &RsxNode) -> String {
    let label = node
        .get_prop("label")
        .map(|s| s.to_string())
        .unwrap_or_else(|| text_or_children(node));
    let variant = node.get_prop("variant").unwrap_or("default");
    match variant {
        "success" => format!("\x1b[1;32m● {}\x1b[0m", label),
        "warning" => format!("\x1b[1;33m● {}\x1b[0m", label),
        "error" => format!("\x1b[1;31m● {}\x1b[0m", label),
        "info" => format!("\x1b[1;34m● {}\x1b[0m", label),
        _ => format!("\x1b[1m({})\x1b[0m", label),
    }
}

fn render_tag(node: &RsxNode) -> String {
    let label = text_or_children(node);
    format!("[{}]", label)
}

fn render_kbd(node: &RsxNode) -> String {
    let label = text_or_children(node);
    format!("[{}]", label)
}

fn render_link(node: &RsxNode) -> String {
    let label = text_or_children(node);
    let href = node.get_prop("href").unwrap_or("");
    if href.is_empty() {
        format!("\x1b[4m{}\x1b[0m", label)
    } else {
        format!("\x1b[4m{}\x1b[0m ({})", label, href)
    }
}

fn render_avatar(node: &RsxNode) -> String {
    let initials = text_or_children(node);
    format!("({})", initials)
}

fn render_spinner(node: &RsxNode) -> String {
    let spinner_type = node.get_prop("type").unwrap_or("dots");
    let frame = node.get_prop_parsed::<usize>("frame").unwrap_or(0);
    let frames: &[&str] = match spinner_type {
        "line" => &["-", "\\", "|", "/"],
        "bounce" => &["⠁", "⠂", "⠄", "⡀", "⢀", "⠠", "⠐", "⠈"],
        _ => &["⣾", "⣽", "⣻", "⢿", "⡿", "⣟", "⣯", "⣷"],
    };
    let label = node.get_prop("label").unwrap_or("");
    let icon = frames[frame % frames.len()];
    if label.is_empty() {
        icon.to_string()
    } else {
        format!("{} {}", icon, label)
    }
}

fn render_progress_bar(node: &RsxNode) -> String {
    let value = node.get_prop_parsed::<f32>("value").unwrap_or(0.0);
    let max = node.get_prop_parsed::<f32>("max").unwrap_or(100.0);
    let width = node.get_prop_parsed::<usize>("width").unwrap_or(20);
    let ratio = (value / max).clamp(0.0, 1.0);
    let filled = (ratio * width as f32).round() as usize;
    format!(
        "[{}{}] {:>3}%",
        "█".repeat(filled),
        "░".repeat(width - filled),
        (ratio * 100.0) as usize
    )
}

fn render_checkbox(node: &RsxNode) -> String {
    let label = text_or_children(node);
    let checked = node.has_prop("checked");
    let marker = if checked { "[x]" } else { "[ ]" };
    format!("{} {}", marker, label)
}

fn render_switch(node: &RsxNode) -> String {
    let label = text_or_children(node);
    let on = node.has_prop("on");
    let toggle = if on {
        "⬤────"
    } else {
        "────⬤"
    };
    if label.is_empty() {
        toggle.to_string()
    } else {
        format!("{} {}", toggle, label)
    }
}

fn render_gauge(node: &RsxNode) -> String {
    let value = node.get_prop_parsed::<f32>("value").unwrap_or(0.0);
    let max = node.get_prop_parsed::<f32>("max").unwrap_or(100.0);
    let width = node.get_prop_parsed::<usize>("width").unwrap_or(20);
    let label = node.get_prop("label").unwrap_or("");
    let ratio = (value / max).clamp(0.0, 1.0);
    let filled = (ratio * width as f32).round() as usize;
    let bar = format!("{}{}", "█".repeat(filled), "░".repeat(width - filled));
    if label.is_empty() {
        bar
    } else {
        format!("{}: {}", label, bar)
    }
}

fn render_modal(node: &RsxNode) -> String {
    let title = node.get_prop("title").unwrap_or("Dialog");
    let content = child_render(&node.children);
    let w = content
        .lines()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(0)
        .max(title.len() + 4);
    let top = format!(
        "╔ {} {}╗",
        title,
        "─".repeat(w.saturating_sub(title.len() + 2))
    );
    let bottom = format!("╚{}╝", "═".repeat(w + 2));
    let inner: String = content
        .lines()
        .map(|l| format!("║ {:<width$} ║", l, width = w))
        .collect::<Vec<_>>()
        .join("\n");
    format!("{}\n{}\n{}", top, inner, bottom)
}

fn render_tooltip(node: &RsxNode) -> String {
    let label = text_or_children(node);
    format!("💡 {}", label)
}

fn render_alert(node: &RsxNode) -> String {
    let variant = node.get_prop("variant").unwrap_or("info");
    let content = text_or_children(node);
    let icon = match variant {
        "success" => "✓",
        "warning" => "⚠",
        "error" => "✗",
        _ => "ℹ",
    };
    format!("{} {}", icon, content)
}

fn render_card(node: &RsxNode) -> String {
    let title = node.get_prop("title").unwrap_or("");
    let content = child_render(&node.children);
    let w = content
        .lines()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(0)
        .max(title.len());
    if title.is_empty() {
        format!(
            "┌{}┐\n│ {} │\n└{}┘",
            "─".repeat(w + 2),
            content,
            "─".repeat(w + 2)
        )
    } else {
        let top = format!(
            "┌ {} {}┐",
            title,
            "─".repeat(w.saturating_sub(title.len() + 1))
        );
        let bottom = format!("└{}┘", "─".repeat(w + 2));
        let inner: String = content
            .lines()
            .map(|l| format!("│ {:<width$} │", l, width = w))
            .collect::<Vec<_>>()
            .join("\n");
        format!("{}\n{}\n{}", top, inner, bottom)
    }
}

fn render_heading(node: &RsxNode) -> String {
    let level = node.get_prop_parsed::<usize>("level").unwrap_or(1);
    let content = text_or_children(node);
    match level {
        1 => format!(
            "\x1b[1m{}\x1b[0m\n{}",
            content,
            "═".repeat(content.chars().count())
        ),
        2 => format!(
            "\x1b[1m{}\x1b[0m\n{}",
            content,
            "─".repeat(content.chars().count())
        ),
        _ => format!("\x1b[1m{}\x1b[0m", content),
    }
}

fn render_paragraph(node: &RsxNode) -> String {
    text_or_children(node)
}

fn render_glow_text(node: &RsxNode) -> String {
    let content = text_or_children(node);
    let color = node.get_prop("color").unwrap_or("cyan");
    format!("{}{}\x1b[1m\x1b[0m", ansi_color(color), content)
}

fn render_gradient(node: &RsxNode) -> String {
    let content = text_or_children(node);
    let chars: Vec<char> = content.chars().collect();
    let mut out = String::new();
    for (i, ch) in chars.iter().enumerate() {
        let t = if chars.len() > 1 {
            i as f32 / (chars.len() - 1) as f32
        } else {
            0.0
        };
        let color = (16.0 + t * 200.0) as u8;
        out.push_str(&format!("\x1b[38;5;{}m{}", color, ch));
    }
    out.push_str("\x1b[0m");
    out
}

fn render_gradient_border(node: &RsxNode) -> String {
    let content = text_or_children(node);
    let width = content.chars().count() + 4;
    format!(
        "┌{}┐\n│ {} │\n└{}┘",
        "─".repeat(width),
        content,
        "─".repeat(width)
    )
}

fn render_gradient_progress(node: &RsxNode) -> String {
    let value = node.get_prop_parsed::<f32>("value").unwrap_or(0.0);
    let max = node.get_prop_parsed::<f32>("max").unwrap_or(100.0);
    let width = node.get_prop_parsed::<usize>("width").unwrap_or(24);
    let ratio = (value / max).clamp(0.0, 1.0);
    let filled = (ratio * width as f32).round() as usize;
    let mut out = String::from("[");
    for i in 0..width {
        if i < filled {
            let t = i as f64 / width as f64;
            let c = if t < 0.33 {
                "\x1b[32m"
            } else if t < 0.66 {
                "\x1b[33m"
            } else {
                "\x1b[31m"
            };
            out.push_str(c);
            out.push('█');
            out.push_str("\x1b[0m");
        } else {
            out.push('░');
        }
    }
    out.push(']');
    out.push_str(&format!(" {:>3}%", (ratio * 100.0) as usize));
    out
}

fn render_shadow(node: &RsxNode) -> String {
    let content = text_or_children(node);
    let offset = node.get_prop_parsed::<usize>("offset").unwrap_or(1);
    let shadow = format!("\x1b[2m{}\x1b[0m", content);
    let padding = " ".repeat(offset);
    format!("{}\n{}{}", shadow, padding, content)
}

fn render_transition(node: &RsxNode) -> String {
    let content = text_or_children(node);
    let phase = node.get_prop("phase").unwrap_or("idle");
    format!("[{}] {}", phase, content)
}

fn render_reveal_transition(node: &RsxNode) -> String {
    let content = text_or_children(node);
    let progress = node.get_prop_parsed::<f32>("progress").unwrap_or(1.0);
    let chars: Vec<char> = content.chars().collect();
    let visible = (progress * chars.len() as f32).round() as usize;
    chars.iter().take(visible).collect()
}

fn render_animate_presence(node: &RsxNode) -> String {
    let present = node.has_prop("present");
    if present {
        child_render(&node.children)
    } else {
        String::new()
    }
}

fn render_digits(node: &RsxNode) -> String {
    let value = text_or_children(node);
    crate::components::Digits::new(&value).render()
}

fn render_image(node: &RsxNode) -> String {
    let src = node.get_prop("src").unwrap_or("image");
    let width = node.get_prop_parsed::<usize>("width").unwrap_or(24);
    let height = node.get_prop_parsed::<usize>("height").unwrap_or(8);
    let alt = node.get_prop("alt").unwrap_or("image");
    format!("[Image {}x{} src={} alt=\"{}\"]", width, height, src, alt)
}

fn render_diagram(node: &RsxNode) -> String {
    let content = text_or_children(node);
    format!("[Diagram] {}", content)
}

fn render_canvas(node: &RsxNode) -> String {
    let content = text_or_children(node);
    format!("[Canvas] {}", content)
}

fn render_table(node: &RsxNode) -> String {
    let content = text_or_children(node);
    let rows: Vec<&str> = content.lines().collect();
    if rows.is_empty() {
        return String::new();
    }
    rows.iter()
        .enumerate()
        .map(|(i, r)| {
            if i == 0 {
                format!("  {}", r)
            } else {
                format!("  {}", r)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn render_tree(node: &RsxNode) -> String {
    child_render(&node.children)
}

fn render_select(node: &RsxNode) -> String {
    let content = text_or_children(node);
    format!("[▼ {}]", content)
}

fn render_tabs(node: &RsxNode) -> String {
    let content = text_or_children(node);
    let active = node.get_prop_parsed::<usize>("active").unwrap_or(0);
    let items: Vec<&str> = content.split('|').collect();
    items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            if i == active {
                format!("\x1b[7m{}\x1b[0m", item.trim())
            } else {
                item.trim().to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" │ ")
}

fn render_accordion(node: &RsxNode) -> String {
    child_render(&node.children)
}

fn render_collapsible(node: &RsxNode) -> String {
    let title = node.get_prop("title").unwrap_or("");
    let content = text_or_children(node);
    let open = node.has_prop("open");
    let marker = if open { "▼" } else { "▶" };
    if open && !content.is_empty() {
        format!("{} {}\n  {}", marker, title, content)
    } else {
        format!("{} {}", marker, title)
    }
}

fn render_stepper(node: &RsxNode) -> String {
    let content = text_or_children(node);
    let steps: Vec<&str> = content.split('|').collect();
    let current = node.get_prop_parsed::<usize>("current").unwrap_or(0);
    steps
        .iter()
        .enumerate()
        .map(|(i, s)| {
            if i < current {
                format!("\x1b[32m✓ {}\x1b[0m", s.trim())
            } else if i == current {
                format!("\x1b[1m● {}\x1b[0m", s.trim())
            } else {
                format!("○ {}", s.trim())
            }
        })
        .collect::<Vec<_>>()
        .join(" → ")
}

fn render_toast(node: &RsxNode) -> String {
    let content = text_or_children(node);
    let level = node.get_prop("level").unwrap_or("info");
    let icon = match level {
        "success" => "✓",
        "warning" => "⚠",
        "error" => "✗",
        _ => "ℹ",
    };
    format!("{} {}", icon, content)
}

fn render_form(node: &RsxNode) -> String {
    child_render(&node.children)
}

fn render_menu(node: &RsxNode) -> String {
    let content = text_or_children(node);
    let items: Vec<&str> = content.lines().collect();
    let selected = node.get_prop_parsed::<usize>("selected").unwrap_or(0);
    items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            if i == selected {
                format!("> {}", item)
            } else {
                format!("  {}", item)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn render_sparkline(node: &RsxNode) -> String {
    let content = text_or_children(node);
    format!("▁▂▃▄▅▆▇█ {}", content)
}

fn render_bar_chart(_node: &RsxNode) -> String {
    "[BarChart]".to_string()
}
fn render_line_chart(_node: &RsxNode) -> String {
    "[LineChart]".to_string()
}
fn render_histogram(_node: &RsxNode) -> String {
    "[Histogram]".to_string()
}
fn render_heatmap(_node: &RsxNode) -> String {
    "[Heatmap]".to_string()
}
fn render_area_chart(_node: &RsxNode) -> String {
    "[AreaChart]".to_string()
}
fn render_scatter_plot(_node: &RsxNode) -> String {
    "[ScatterPlot]".to_string()
}
fn render_rich_log(node: &RsxNode) -> String {
    child_render(&node.children)
}

fn render_timer(node: &RsxNode) -> String {
    let content = text_or_children(node);
    format!("TIMER {}", content)
}

fn render_stopwatch(node: &RsxNode) -> String {
    let content = text_or_children(node);
    format!("STOP {}", content)
}

fn render_welcome(node: &RsxNode) -> String {
    let title = node.get_prop("title").unwrap_or("Welcome");
    let content = text_or_children(node);
    format!("{}\n{}", title, content)
}

fn render_focus_group(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_overlay(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_virtual_list(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_select_input(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_static_view(node: &RsxNode) -> String {
    child_render(&node.children)
}

fn render_breadcrumb(node: &RsxNode) -> String {
    let content = text_or_children(node);
    content
        .split('/')
        .map(|s| s.trim())
        .collect::<Vec<_>>()
        .join(" > ")
}

fn render_radio_group(node: &RsxNode) -> String {
    let content = text_or_children(node);
    let items: Vec<&str> = content.split('|').collect();
    let selected = node.get_prop_parsed::<usize>("selected").unwrap_or(0);
    items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            if i == selected {
                format!("(x) {}", item.trim())
            } else {
                format!("( ) {}", item.trim())
            }
        })
        .collect::<Vec<_>>()
        .join("  ")
}

fn render_search_input(node: &RsxNode) -> String {
    let placeholder = node.get_prop("placeholder").unwrap_or("Search...");
    format!("[🔍 {}]", placeholder)
}

fn render_masked_input(node: &RsxNode) -> String {
    let mask = node.get_prop("mask").unwrap_or("###");
    format!("[{}]", mask)
}

fn render_list_view(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_ordered_list(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_unordered_list(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_definition_list(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_pretty(node: &RsxNode) -> String {
    text_or_children(node)
}
fn render_data_grid(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_tabbed_content(node: &RsxNode) -> String {
    child_render(&node.children)
}

fn render_header(node: &RsxNode) -> String {
    let title = node.get_prop("title").unwrap_or("");
    let subtitle = node.get_prop("subtitle").unwrap_or("");
    if subtitle.is_empty() {
        format!("\x1b[1m{}\x1b[0m", title)
    } else {
        format!("\x1b[1m{}\x1b[0m\n{}", title, subtitle)
    }
}

fn render_footer(node: &RsxNode) -> String {
    let content = text_or_children(node);
    format!("─ {}", content)
}

fn render_confirm_dialog(node: &RsxNode) -> String {
    let title = node.get_prop("title").unwrap_or("Confirm?");
    let content = text_or_children(node);
    let top = format!("\u{2554} {} \u{2557}", title);
    let bottom =
        "\u{255A}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{255D}".to_string();
    let mid = format!("\u{2551} {} \u{2551}", content);
    format!("{}\n{}\n{}", top, mid, bottom)
}

fn render_keyboard_help(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_inline_diff(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_diff_view(node: &RsxNode) -> String {
    child_render(&node.children)
}

fn render_markdown(node: &RsxNode) -> String {
    crate::components::Markdown::new(&text_or_children(node)).render()
}

fn render_markdown_viewer(node: &RsxNode) -> String {
    let content = text_or_children(node);
    crate::components::MarkdownViewer::new(&content).render()
}

fn render_directory_tree(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_file_picker(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_command_palette(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_option_list(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_selection_list(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_chat_input(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_date_picker(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_calendar(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_command_dropdown(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_help_panel(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_status_message(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_loading_indicator(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_content_switcher(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_paginator(node: &RsxNode) -> String {
    child_render(&node.children)
}

fn render_approval_prompt(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_blink_dot(_node: &RsxNode) -> String {
    "●".to_string()
}
fn render_command_block(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_shimmer_text(node: &RsxNode) -> String {
    text_or_children(node)
}
fn render_token_stream(node: &RsxNode) -> String {
    text_or_children(node)
}
fn render_streaming_text(node: &RsxNode) -> String {
    text_or_children(node)
}
fn render_context_window(node: &RsxNode) -> String {
    text_or_children(node)
}
fn render_cost_tracker(node: &RsxNode) -> String {
    text_or_children(node)
}
fn render_performance_hud(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_syntax_highlight(node: &RsxNode) -> String {
    text_or_children(node)
}
fn render_status_line(node: &RsxNode) -> String {
    text_or_children(node)
}
fn render_message_bubble(node: &RsxNode) -> String {
    text_or_children(node)
}
fn render_model_badge(node: &RsxNode) -> String {
    text_or_children(node)
}
fn render_operation_tree(node: &RsxNode) -> String {
    child_render(&node.children)
}
fn render_text_input(node: &RsxNode) -> String {
    let placeholder = node.get_prop("placeholder").unwrap_or("");
    let value = text_or_children(node);
    if value.is_empty() {
        format!("[{}]", placeholder)
    } else {
        format!("[{}]", value)
    }
}
fn render_text_area(node: &RsxNode) -> String {
    let placeholder = node.get_prop("placeholder").unwrap_or("");
    let value = text_or_children(node);
    if value.is_empty() {
        format!("[{}]", placeholder)
    } else {
        format!("[{}]", value)
    }
}

fn render_fallback(node: &RsxNode) -> String {
    let props_str: Vec<String> = node
        .props
        .iter()
        .map(|(k, v)| format!("{}=\"{}\"", k, v))
        .collect();
    let props_part = if props_str.is_empty() {
        String::new()
    } else {
        format!(" {}", props_str.join(" "))
    };
    let content = text_or_children(node);
    if content.is_empty() && node.children.is_empty() {
        format!("<{}{}/>", node.tag, props_part)
    } else {
        let children = child_render(&node.children);
        format!(
            "<{}{}>{}{}</{}>",
            node.tag, props_part, content, children, node.tag
        )
    }
}

fn ansi_color(name: &str) -> String {
    match name {
        "black" => "\x1b[38;5;0m".to_string(),
        "red" => "\x1b[38;5;1m".to_string(),
        "green" => "\x1b[38;5;2m".to_string(),
        "yellow" => "\x1b[38;5;3m".to_string(),
        "blue" => "\x1b[38;5;4m".to_string(),
        "magenta" => "\x1b[38;5;5m".to_string(),
        "cyan" => "\x1b[38;5;6m".to_string(),
        "white" => "\x1b[38;5;7m".to_string(),
        "bright_black" | "gray" => "\x1b[38;5;8m".to_string(),
        "bright_red" => "\x1b[38;5;9m".to_string(),
        "bright_green" => "\x1b[38;5;10m".to_string(),
        "bright_yellow" => "\x1b[38;5;11m".to_string(),
        "bright_blue" => "\x1b[38;5;12m".to_string(),
        "bright_magenta" => "\x1b[38;5;13m".to_string(),
        "bright_cyan" => "\x1b[38;5;14m".to_string(),
        "bright_white" => "\x1b[38;5;15m".to_string(),
        hex if hex.starts_with('#') && hex.len() == 7 => {
            if let (Ok(r), Ok(g), Ok(b)) = (
                u8::from_str_radix(&hex[1..3], 16),
                u8::from_str_radix(&hex[3..5], 16),
                u8::from_str_radix(&hex[5..7], 16),
            ) {
                format!("\x1b[38;2;{};{};{}m", r, g, b)
            } else {
                String::new()
            }
        }
        num if num.chars().all(|c| c.is_ascii_digit()) => {
            format!("\x1b[38;5;{}m", num)
        }
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rsx::RsxNode;

    #[test]
    fn test_render_box_with_border() {
        let node = RsxNode::new("box")
            .set_prop("title", "Test")
            .set_prop("border", "true")
            .add_child(RsxNode::text("Hello"));
        let out = render_node(&node);
        assert!(out.contains("Test"));
        assert!(out.contains("Hello"));
        assert!(out.contains("┌"));
        assert!(out.contains("└"));
    }

    #[test]
    fn test_render_text_bold() {
        let node = RsxNode::new("text")
            .set_prop("bold", "true")
            .add_child(RsxNode::text("Bold"));
        let out = render_node(&node);
        assert!(out.contains("\x1b[1m"));
        assert!(out.contains("Bold"));
    }

    #[test]
    fn test_render_button_focused() {
        let node = RsxNode::new("button")
            .set_prop("focused", "true")
            .add_child(RsxNode::text("OK"));
        let out = render_node(&node);
        assert!(out.contains("\x1b[7m"));
        assert!(out.contains("OK"));
    }

    #[test]
    fn test_render_fallback_unknown_tag() {
        let node = RsxNode::new("custom")
            .set_prop("foo", "bar")
            .add_child(RsxNode::text("content"));
        let out = render_node(&node);
        assert!(out.contains("custom"));
        assert!(out.contains("content"));
    }

    #[test]
    fn test_render_checkbox() {
        let checked = RsxNode::new("checkbox")
            .set_prop("checked", "true")
            .add_child(RsxNode::text("Done"));
        assert!(render_node(&checked).contains("[x]"));
        let unchecked = RsxNode::new("checkbox").add_child(RsxNode::text("Todo"));
        assert!(render_node(&unchecked).contains("[ ]"));
    }

    #[test]
    fn test_render_progress_bar() {
        let node = RsxNode::new("progress_bar")
            .set_prop("value", "50")
            .set_prop("max", "100")
            .set_prop("width", "10");
        let out = render_node(&node);
        assert!(out.contains("█"));
        assert!(out.contains("░"));
        assert!(out.contains("50%"));
    }
}
