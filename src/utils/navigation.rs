//! Navigation utilities for list and menu components.

/// Find the next navigable index in the given direction, wrapping around.
///
/// Returns `fallback` (defaults to `from`) if no navigable index is found.
pub fn find_next_navigable(
    count: usize,
    from: usize,
    direction: i32,
    is_navigable: &dyn Fn(usize) -> bool,
    fallback: Option<usize>,
) -> usize {
    let fb = fallback.unwrap_or(from);
    if count == 0 {
        return fb;
    }
    let dir = if direction >= 0 { 1i32 } else { -1i32 };
    for i in 0..count {
        let idx = ((from as i32 + dir * (i as i32 + 1)).rem_euclid(count as i32)) as usize;
        if is_navigable(idx) {
            return idx;
        }
    }
    fb
}

/// Compute a scroll window that keeps the active item centered when possible.
pub fn compute_scroll_window(
    total: usize,
    active_index: usize,
    max_visible: usize,
) -> (usize, usize) {
    if total <= max_visible {
        return (0, total);
    }
    let half_page = max_visible / 2;
    let start = (active_index.saturating_sub(half_page)).min(total - max_visible);
    let end = start + max_visible;
    (start, end)
}

/// Find the first navigable index scanning forward from index 0.
pub fn find_first_navigable(
    count: usize,
    is_navigable: &dyn Fn(usize) -> bool,
    fallback: usize,
) -> usize {
    for i in 0..count {
        if is_navigable(i) {
            return i;
        }
    }
    fallback
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_next_navigable_forward() {
        let result = find_next_navigable(5, 0, 1, &|i| i != 0, None);
        assert_eq!(result, 1);
    }

    #[test]
    fn test_find_next_navigable_wrap() {
        let result = find_next_navigable(5, 4, 1, &|_| true, None);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_find_next_navigable_backward() {
        let result = find_next_navigable(5, 0, -1, &|_| true, None);
        assert_eq!(result, 4);
    }

    #[test]
    fn test_compute_scroll_window_small() {
        let (start, end) = compute_scroll_window(5, 2, 10);
        assert_eq!(start, 0);
        assert_eq!(end, 5);
    }

    #[test]
    fn test_compute_scroll_window_centered() {
        let (start, end) = compute_scroll_window(100, 50, 10);
        assert_eq!(start, 45);
        assert_eq!(end, 55);
    }

    #[test]
    fn test_find_first_navigable() {
        let result = find_first_navigable(5, &|i| i >= 2, 0);
        assert_eq!(result, 2);
    }

    #[test]
    fn test_find_first_navigable_fallback() {
        let result = find_first_navigable(5, &|_| false, 99);
        assert_eq!(result, 99);
    }
}
