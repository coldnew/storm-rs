//! Layout measurement utilities.

/// Measured bounding box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundingBox {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

/// Get the bounding box of a layout node.
pub fn get_boundingBox(x: usize, y: usize, width: usize, height: usize) -> BoundingBox {
    BoundingBox {
        x,
        y,
        width,
        height,
    }
}

/// Get width from a bounding box.
pub fn get_width(box_: &BoundingBox) -> usize {
    box_.width
}

/// Get height from a bounding box.
pub fn get_height(box_: &BoundingBox) -> usize {
    box_.height
}

/// Test if a point is inside a bounding box.
pub fn hit_test(box_: &BoundingBox, px: usize, py: usize) -> bool {
    px >= box_.x && px < box_.x + box_.width && py >= box_.y && py < box_.y + box_.height
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hit_test() {
        let box_ = get_boundingBox(5, 3, 10, 8);
        assert!(hit_test(&box_, 7, 5));
        assert!(!hit_test(&box_, 3, 5));
        assert!(!hit_test(&box_, 15, 5));
    }
}
