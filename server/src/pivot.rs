use crate::Pose;

/// The two central grid coordinates coincide on an even span. On an odd
/// span use the upper one when reflecting an axis, so turns are reversible.
#[derive(Debug, Clone, Copy)]
pub struct Pivot {
    x: i32,
    y: i32,
    reflected_x: i32,
    reflected_y: i32,
}

impl Pivot {
    pub fn for_group(first: Pose, remaining: impl Iterator<Item = Pose>) -> Self {
        let (mut x_min, mut y_min) = (first.x, first.y);
        let (mut x_max, mut y_max) = (first.x, first.y);
        for pose in remaining {
            x_min = x_min.min(pose.x);
            x_max = x_max.max(pose.x);
            y_min = y_min.min(pose.y);
            y_max = y_max.max(pose.y);
        }
        let x = i32::midpoint(x_min, x_max);
        let y = i32::midpoint(y_min, y_max);
        Self {
            x,
            y,
            reflected_x: x_min + (x_max - x),
            reflected_y: y_min + (y_max - y),
        }
    }

    pub(crate) fn rotate(self, pose: Pose, turns: i32) -> (i32, i32) {
        let (dx, dy) = match turns {
            1 => (self.reflected_y - pose.y, pose.x - self.x),
            2 => (self.reflected_x - pose.x, self.reflected_y - pose.y),
            3 => (pose.y - self.y, self.reflected_x - pose.x),
            _ => return (pose.x, pose.y),
        };
        (self.x + dx, self.y + dy)
    }
}

#[cfg(test)]
mod tests {
    use super::Pivot;
    use crate::Pose;

    fn rotated(group: [Pose; 3], turns: i32) -> [Pose; 3] {
        let [first, second, third] = group;
        let pivot = Pivot::for_group(first, [second, third].into_iter());
        group.map(|pose| pose.transformed(pivot, 0, 0, turns).unwrap())
    }

    #[test]
    fn turns_preserve_group_positions_across_every_span_parity() {
        for width in [100, 101] {
            for height in [60, 61] {
                let original = [
                    Pose::at(420, 250).unwrap(),
                    Pose::at(420 + width, 250 + height).unwrap(),
                    Pose::at(435, 280).unwrap(),
                ];
                let right = rotated(original, 1);
                assert_eq!(rotated(right, -1), original);
                assert_eq!(rotated(right, 1), rotated(original, 2));
                assert_eq!(rotated(rotated(original, 2), 2), original);
            }
        }
    }
}
