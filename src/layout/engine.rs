//! Layout engine for flexbox/grid layout computation.

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Layout properties for a node.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutProps {
    pub display: Display,
    pub flex_direction: FlexDirection,
    pub flex_wrap: FlexWrap,
    pub flex_grow: f32,
    pub flex_shrink: f32,
    pub flex_basis: Option<f32>,
    pub justify_content: Justify,
    pub align_items: Align,
    pub align_self: AlignSelf,
    pub align_content: Align,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub min_width: Option<f32>,
    pub min_height: Option<f32>,
    pub max_width: Option<f32>,
    pub max_height: Option<f32>,
    pub padding_top: f32,
    pub padding_right: f32,
    pub padding_bottom: f32,
    pub padding_left: f32,
    pub margin_top: f32,
    pub margin_right: f32,
    pub margin_bottom: f32,
    pub margin_left: f32,
    pub gap: f32,
    pub row_gap: f32,
    pub column_gap: f32,
    pub overflow_x: Overflow,
    pub overflow_y: Overflow,
    pub position: Position,
    pub top: Option<f32>,
    pub right: Option<f32>,
    pub bottom: Option<f32>,
    pub left: Option<f32>,
    pub grid_template_columns: Vec<GridTrack>,
    pub grid_template_rows: Vec<GridTrack>,
    pub grid_auto_flow: GridAutoFlow,
    pub grid_column_start: Option<i32>,
    pub grid_column_end: Option<i32>,
    pub grid_row_start: Option<i32>,
    pub grid_row_end: Option<i32>,
}

impl Default for LayoutProps {
    fn default() -> Self {
        Self {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            flex_wrap: FlexWrap::NoWrap,
            flex_grow: 0.0,
            flex_shrink: 1.0,
            flex_basis: None,
            justify_content: Justify::FlexStart,
            align_items: Align::Stretch,
            align_self: AlignSelf::Auto,
            align_content: Align::Stretch,
            width: None,
            height: None,
            min_width: None,
            min_height: None,
            max_width: None,
            max_height: None,
            padding_top: 0.0,
            padding_right: 0.0,
            padding_bottom: 0.0,
            padding_left: 0.0,
            margin_top: 0.0,
            margin_right: 0.0,
            margin_bottom: 0.0,
            margin_left: 0.0,
            gap: 0.0,
            row_gap: 0.0,
            column_gap: 0.0,
            overflow_x: Overflow::Visible,
            overflow_y: Overflow::Visible,
            position: Position::Static,
            top: None,
            right: None,
            bottom: None,
            left: None,
            grid_template_columns: Vec::new(),
            grid_template_rows: Vec::new(),
            grid_auto_flow: GridAutoFlow::Row,
            grid_column_start: None,
            grid_column_end: None,
            grid_row_start: None,
            grid_row_end: None,
        }
    }
}

/// Display type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Display {
    Flex,
    Grid,
    None,
}

/// Flex direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FlexDirection {
    Row,
    RowReverse,
    Column,
    ColumnReverse,
}

/// Flex wrap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FlexWrap {
    NoWrap,
    Wrap,
    WrapReverse,
}

/// Justify content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Justify {
    FlexStart,
    FlexEnd,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

/// Align items.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Align {
    FlexStart,
    FlexEnd,
    Center,
    Stretch,
    Baseline,
}

/// Align self.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AlignSelf {
    Auto,
    FlexStart,
    FlexEnd,
    Center,
    Stretch,
    Baseline,
}

/// Overflow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Overflow {
    Visible,
    Hidden,
    Scroll,
}

/// Position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Position {
    Static,
    Relative,
    Absolute,
}

/// Grid auto flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GridAutoFlow {
    Row,
    Column,
    Dense,
    RowDense,
    ColumnDense,
}

/// Grid track size.
#[derive(Debug, Clone, PartialEq)]
pub enum GridTrack {
    Fixed(f32),
    Fraction(f32),
    Auto,
    MinContent,
    MaxContent,
}

/// Result of layout computation.
#[derive(Debug, Clone)]
pub struct LayoutResult {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub children: Vec<LayoutResult>,
}

/// Layout node in the tree.
#[derive(Debug)]
pub struct LayoutNode {
    pub props: LayoutProps,
    pub children: Vec<LayoutNode>,
    pub natural_width: Option<f32>,
    pub natural_height: Option<f32>,
}

impl LayoutNode {
    pub fn new(props: LayoutProps) -> Self {
        Self {
            props,
            children: Vec::new(),
            natural_width: None,
            natural_height: None,
        }
    }

    pub fn with_children(mut self, children: Vec<LayoutNode>) -> Self {
        self.children = children;
        self
    }

    pub fn with_natural_size(mut self, width: f32, height: f32) -> Self {
        self.natural_width = Some(width);
        self.natural_height = Some(height);
        self
    }

    pub fn children_mut(&mut self) -> &mut Vec<LayoutNode> {
        &mut self.children
    }
}

/// Compute layout for a node tree.
pub fn compute_layout(
    node: &LayoutNode,
    available_width: f32,
    available_height: f32,
) -> LayoutResult {
    match node.props.display {
        Display::None => LayoutResult {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
            children: Vec::new(),
        },
        Display::Flex => compute_flex_layout(node, available_width, available_height),
        Display::Grid => compute_grid_layout(node, available_width, available_height),
    }
}

/// Compute flexbox layout.
fn compute_flex_layout(
    node: &LayoutNode,
    available_width: f32,
    available_height: f32,
) -> LayoutResult {
    let padding_x = node.props.padding_left + node.props.padding_right;
    let padding_y = node.props.padding_top + node.props.padding_bottom;
    let margin_x = node.props.margin_left + node.props.margin_right;
    let margin_y = node.props.margin_top + node.props.margin_bottom;

    let computed_width = node.props.width.unwrap_or(available_width - margin_x);
    let computed_height = node.props.height.unwrap_or(available_height - margin_y);

    let inner_width = (computed_width - padding_x).max(0.0);
    let inner_height = (computed_height - padding_y).max(0.0);

    let is_row = matches!(
        node.props.flex_direction,
        FlexDirection::Row | FlexDirection::RowReverse
    );

    let main_size = if is_row { inner_width } else { inner_height };
    let cross_size = if is_row { inner_height } else { inner_width };

    // Measure children - first pass: measure non-flex children
    let mut child_results: Vec<LayoutResult> = Vec::with_capacity(node.children.len());
    let mut total_main: f32 = 0.0;
    let mut max_cross: f32 = 0.0;
    let mut total_grow: f32 = 0.0;
    let mut flex_children: Vec<usize> = Vec::new();

    for (i, child) in node.children.iter().enumerate() {
        let child_margin_x = child.props.margin_left + child.props.margin_right;
        let child_margin_y = child.props.margin_top + child.props.margin_bottom;

        let child_avail_cross = if is_row {
            cross_size - child_margin_y
        } else {
            cross_size - child_margin_x
        };

        // For flex children, measure with 0 main size first
        let child_avail_main = if child.props.flex_grow > 0.0 {
            0.0
        } else if is_row {
            main_size - total_main - child_margin_x
        } else {
            main_size - total_main - child_margin_y
        };

        let child_result = if is_row {
            compute_layout(child, child_avail_main.max(0.0), child_avail_cross.max(0.0))
        } else {
            compute_layout(child, child_avail_cross.max(0.0), child_avail_main.max(0.0))
        };

        let child_main = if is_row {
            child_result.width
        } else {
            child_result.height
        };
        let child_cross = if is_row {
            child_result.height
        } else {
            child_result.width
        };

        if child.props.flex_grow > 0.0 {
            flex_children.push(i);
            total_grow += child.props.flex_grow;
        } else {
            total_main += child_main
                + if is_row {
                    child_margin_x
                } else {
                    child_margin_y
                };
        }

        max_cross = max_cross.max(child_cross);
        child_results.push(child_result);
    }

    // Add gaps
    let gap_count = node.children.len().saturating_sub(1);
    let gap_total = if is_row {
        node.props.column_gap * gap_count as f32
    } else {
        node.props.row_gap * gap_count as f32
    };
    total_main += gap_total;

    // Distribute remaining space to flex children
    let remaining_main = (main_size - total_main).max(0.0);
    if total_grow > 0.0 && remaining_main > 0.0 {
        for &i in &flex_children {
            let grow_ratio = node.children[i].props.flex_grow / total_grow;
            let extra = remaining_main * grow_ratio;
            if is_row {
                child_results[i].width += extra;
            } else {
                child_results[i].height += extra;
            }
        }
    }

    // Position children
    let mut main_offset = if is_row {
        node.props.padding_left
    } else {
        node.props.padding_top
    };
    let justify_offset = compute_justify_offset(&node.props, main_size, total_main);

    for (i, child_result) in child_results.iter_mut().enumerate() {
        let child = &node.children[i];
        let child_margin_main = if is_row {
            child.props.margin_left
        } else {
            child.props.margin_top
        };
        let child_margin_cross = if is_row {
            child.props.margin_top
        } else {
            child.props.margin_left
        };

        let child_main = if is_row {
            child_result.width
        } else {
            child_result.height
        };

        main_offset += justify_offset;
        if i > 0 {
            main_offset += if is_row {
                node.props.column_gap
            } else {
                node.props.row_gap
            };
        }

        let cross_offset = compute_cross_offset(
            &node.props,
            &child.props,
            cross_size,
            if is_row {
                child_result.height
            } else {
                child_result.width
            },
        );

        if is_row {
            child_result.x = main_offset + child_margin_main;
            child_result.y = cross_offset + child_margin_cross;
        } else {
            child_result.x = cross_offset + child_margin_cross;
            child_result.y = main_offset + child_margin_main;
        }

        main_offset += child_main + child_margin_main;
    }

    let final_width = computed_width;
    let final_height = computed_height;

    LayoutResult {
        x: node.props.margin_left,
        y: node.props.margin_top,
        width: final_width,
        height: final_height,
        children: child_results,
    }
}

/// Compute grid layout.
fn compute_grid_layout(
    node: &LayoutNode,
    available_width: f32,
    available_height: f32,
) -> LayoutResult {
    let padding_x = node.props.padding_left + node.props.padding_right;
    let padding_y = node.props.padding_top + node.props.padding_bottom;

    let computed_width = node.props.width.unwrap_or(available_width);
    let computed_height = node.props.height.unwrap_or(available_height);

    let inner_width = (computed_width - padding_x).max(0.0);
    let inner_height = (computed_height - padding_y).max(0.0);

    // Resolve column tracks
    let col_count = node.props.grid_template_columns.len().max(1);
    let mut col_widths = vec![0.0; col_count];
    resolve_grid_tracks(
        &node.props.grid_template_columns,
        inner_width,
        &mut col_widths,
    );

    // Resolve row tracks
    let row_count = node.props.grid_template_rows.len().max(1);
    let mut row_heights = vec![0.0; row_count];
    resolve_grid_tracks(
        &node.props.grid_template_rows,
        inner_height,
        &mut row_heights,
    );

    // Position children in grid cells
    let mut child_results: Vec<LayoutResult> = Vec::with_capacity(node.children.len());
    let mut col_idx = 0;
    let mut row_idx = 0;

    for child in node.children.iter() {
        let col_start = child
            .props
            .grid_column_start
            .unwrap_or((col_idx + 1) as i32) as usize;
        let col_end = child
            .props
            .grid_column_end
            .unwrap_or((col_start + 1) as i32) as usize;
        let row_start = child.props.grid_row_start.unwrap_or((row_idx + 1) as i32) as usize;
        let row_end = child.props.grid_row_end.unwrap_or((row_start + 1) as i32) as usize;

        let x: f32 = col_widths
            .iter()
            .take(col_start.saturating_sub(1))
            .sum::<f32>();
        let y: f32 = row_heights
            .iter()
            .take(row_start.saturating_sub(1))
            .sum::<f32>();
        let width: f32 = col_widths
            .iter()
            .take(col_end)
            .skip(col_start.saturating_sub(1))
            .sum();
        let height: f32 = row_heights
            .iter()
            .take(row_end)
            .skip(row_start.saturating_sub(1))
            .sum();

        let child_result = compute_layout(child, width, height);

        child_results.push(LayoutResult {
            x: x + node.props.padding_left,
            y: y + node.props.padding_top,
            width,
            height,
            children: child_result.children,
        });

        col_idx += 1;
        if col_idx >= col_count {
            col_idx = 0;
            row_idx += 1;
        }
    }

    LayoutResult {
        x: 0.0,
        y: 0.0,
        width: computed_width,
        height: computed_height,
        children: child_results,
    }
}

/// Resolve grid track sizes.
fn resolve_grid_tracks(tracks: &[GridTrack], available: f32, result: &mut Vec<f32>) {
    if tracks.is_empty() {
        if !result.is_empty() {
            result[0] = available;
        }
        return;
    }

    let mut fixed_total: f32 = 0.0;
    let mut fraction_total: f32 = 0.0;

    for track in tracks {
        match track {
            GridTrack::Fixed(size) => fixed_total += *size,
            GridTrack::Fraction(fr) => fraction_total += *fr,
            GridTrack::Auto | GridTrack::MinContent | GridTrack::MaxContent => {
                // Auto tracks get remaining space divided equally
            }
        }
    }

    let remaining = (available - fixed_total).max(0.0);
    let auto_count = tracks
        .iter()
        .filter(|t| {
            matches!(
                t,
                GridTrack::Auto | GridTrack::MinContent | GridTrack::MaxContent
            )
        })
        .count() as f32;
    let auto_size = if auto_count > 0.0 {
        remaining / (auto_count + fraction_total)
    } else {
        0.0
    };
    let fraction_size = if fraction_total > 0.0 {
        remaining / (auto_count + fraction_total)
    } else {
        0.0
    };

    for (i, track) in tracks.iter().enumerate() {
        if i < result.len() {
            result[i] = match track {
                GridTrack::Fixed(size) => *size,
                GridTrack::Fraction(fr) => fr * fraction_size,
                GridTrack::Auto | GridTrack::MinContent | GridTrack::MaxContent => auto_size,
            };
        }
    }
}

/// Compute justify content offset.
fn compute_justify_offset(props: &LayoutProps, container_size: f32, content_size: f32) -> f32 {
    let free_space = container_size - content_size;
    match props.justify_content {
        Justify::FlexStart => 0.0,
        Justify::FlexEnd => free_space.max(0.0),
        Justify::Center => (free_space / 2.0).max(0.0),
        Justify::SpaceBetween => {
            let gaps = props.row_gap.max(props.column_gap);
            if content_size > 0.0 {
                free_space / (content_size / gaps.max(1.0) - 1.0).max(1.0)
            } else {
                0.0
            }
        }
        Justify::SpaceAround => {
            if content_size > 0.0 {
                free_space / content_size
            } else {
                0.0
            }
        }
        Justify::SpaceEvenly => {
            if content_size > 0.0 {
                free_space / (content_size + 1.0)
            } else {
                0.0
            }
        }
    }
}

/// Compute cross-axis alignment offset.
fn compute_cross_offset(
    parent_props: &LayoutProps,
    child_props: &LayoutProps,
    cross_size: f32,
    child_cross: f32,
) -> f32 {
    let align = match child_props.align_self {
        AlignSelf::Auto => parent_props.align_items,
        AlignSelf::FlexStart => Align::FlexStart,
        AlignSelf::FlexEnd => Align::FlexEnd,
        AlignSelf::Center => Align::Center,
        AlignSelf::Stretch => Align::Stretch,
        AlignSelf::Baseline => Align::Baseline,
    };

    let free_space = cross_size - child_cross;
    match align {
        Align::FlexStart => 0.0,
        Align::FlexEnd => free_space.max(0.0),
        Align::Center => (free_space / 2.0).max(0.0),
        Align::Stretch => 0.0,
        Align::Baseline => 0.0,
    }
}

/// Measure natural width of a text string.
pub fn measure_natural_width(text: &str, _max_width: Option<f32>) -> f32 {
    text.width() as f32
}

/// Measure natural height of text content.
pub fn measure_natural_height(text: &str, width: f32) -> f32 {
    if width <= 0.0 {
        return text.width() as f32;
    }
    let width_int = width as usize;
    if width_int == 0 {
        return 1.0;
    }
    let mut current_line_width = 0;
    let mut lines = 1;
    for ch in text.chars() {
        let w = ch.width().unwrap_or(1);
        if current_line_width + w > width_int {
            lines += 1;
            current_line_width = w;
        } else {
            current_line_width += w;
        }
    }
    lines as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_flex_column() {
        let node = LayoutNode::new(LayoutProps {
            width: Some(80.0),
            height: Some(24.0),
            ..Default::default()
        })
        .with_children(vec![
            LayoutNode::new(LayoutProps {
                height: Some(5.0),
                ..Default::default()
            }),
            LayoutNode::new(LayoutProps {
                flex_grow: 1.0,
                ..Default::default()
            }),
        ]);

        let result = compute_layout(&node, 80.0, 24.0);
        assert_eq!(result.width, 80.0);
        assert_eq!(result.height, 24.0);
        assert_eq!(result.children.len(), 2);
        assert_eq!(result.children[0].height, 5.0);
        assert_eq!(result.children[1].height, 19.0);
    }

    #[test]
    fn test_flex_row() {
        let node = LayoutNode::new(LayoutProps {
            width: Some(80.0),
            height: Some(10.0),
            flex_direction: FlexDirection::Row,
            ..Default::default()
        })
        .with_children(vec![
            LayoutNode::new(LayoutProps {
                width: Some(20.0),
                ..Default::default()
            }),
            LayoutNode::new(LayoutProps {
                flex_grow: 1.0,
                ..Default::default()
            }),
        ]);

        let result = compute_layout(&node, 80.0, 10.0);
        assert_eq!(result.children[0].width, 20.0);
        assert_eq!(result.children[1].width, 60.0);
    }

    #[test]
    fn test_grid_layout() {
        let node = LayoutNode::new(LayoutProps {
            display: Display::Grid,
            width: Some(80.0),
            height: Some(24.0),
            grid_template_columns: vec![GridTrack::Fraction(1.0), GridTrack::Fraction(1.0)],
            grid_template_rows: vec![GridTrack::Fixed(24.0)],
            ..Default::default()
        })
        .with_children(vec![
            LayoutNode::new(LayoutProps {
                width: Some(40.0),
                ..Default::default()
            }),
            LayoutNode::new(LayoutProps {
                width: Some(40.0),
                ..Default::default()
            }),
        ]);

        let result = compute_layout(&node, 80.0, 24.0);
        assert_eq!(result.children.len(), 2);
        assert!((result.children[0].x - 0.0).abs() < 0.1);
        assert!((result.children[1].x - 40.0).abs() < 0.1);
    }

    #[test]
    fn test_measure_natural_width() {
        let w = measure_natural_width("hello", None);
        assert_eq!(w, 5.0);
    }

    #[test]
    fn test_measure_natural_height() {
        let h = measure_natural_height("hello\nworld", 10.0);
        assert_eq!(h, 2.0);
    }

    #[test]
    fn test_display_none() {
        let node = LayoutNode::new(LayoutProps {
            display: Display::None,
            ..Default::default()
        });
        let result = compute_layout(&node, 80.0, 24.0);
        assert_eq!(result.width, 0.0);
        assert_eq!(result.height, 0.0);
    }

    #[test]
    fn test_justify_center() {
        let props = LayoutProps {
            justify_content: Justify::Center,
            ..Default::default()
        };
        let offset = compute_justify_offset(&props, 100.0, 60.0);
        assert!((offset - 20.0).abs() < 0.1);
    }

    #[test]
    fn test_align_center() {
        let parent = LayoutProps {
            align_items: Align::Center,
            ..Default::default()
        };
        let child = LayoutProps::default();
        let offset = compute_cross_offset(&parent, &child, 20.0, 10.0);
        assert!((offset - 5.0).abs() < 0.1);
    }
}
