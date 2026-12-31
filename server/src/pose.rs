use crate::Pivot;

/// Centre coordinates in a 1200 by 760 play area, clockwise quarter turns.
#[cfg_attr(target_arch = "wasm32", derive(spacetimedb::SpacetimeType))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pose {
    pub x: i32,
    pub y: i32,
    pub turns: i32,
}

impl Pose {
    /// # Errors
    /// Rejects positions outside the playable area.
    pub fn at(x: i32, y: i32) -> Result<Self, &'static str> {
        if !(80..=1120).contains(&x) || !(80..=680).contains(&y) {
            return Err("keep centres within x 80..1120 and y 80..680");
        }
        Ok(Self { x, y, turns: 0 })
    }

    /// # Errors
    /// Rejects overflow and moves beyond the playable area.
    pub fn transformed(
        self,
        pivot: Pivot,
        dx: i32,
        dy: i32,
        turns: i32,
    ) -> Result<Self, &'static str> {
        let turns = turns.rem_euclid(4);
        let (x, y) = pivot.rotate(self, turns);
        let x = x.checked_add(dx).ok_or("x overflow")?;
        let y = y.checked_add(dy).ok_or("y overflow")?;
        let mut pose = Self::at(x, y)?;
        pose.turns = (self.turns + turns) % 4;
        Ok(pose)
    }
}

#[cfg(test)]
mod tests {
    use super::Pose;
    use crate::Pivot;
    use std::iter;

    fn centre(x: i32, y: i32) -> Pivot {
        Pivot::for_group(Pose::at(x, y).unwrap(), iter::empty())
    }

    #[test]
    fn rotate_about_group_then_translate() {
        let source = Pose::at(400, 300).unwrap();
        let next = source.transformed(centre(500, 300), 10, 5, -1).unwrap();
        assert_eq!((next.x, next.y, next.turns), (510, 405, 3));
        assert_eq!(
            next.transformed(centre(510, 305), -10, -5, 1).unwrap(),
            source
        );
        source
            .transformed(centre(400, 300), i32::MAX, 0, 0)
            .unwrap_err();
        source
            .transformed(centre(400, 300), 0, -221, 0)
            .unwrap_err();
    }
}
