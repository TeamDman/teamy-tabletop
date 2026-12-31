use crate::Content;
use crate::Piece;
use crate::Pose;
use crate::Side;
use crate::card::Card;
use crate::counter::Counter;
use crate::deck::Deck;
use std::collections::BTreeMap;

/// The only representation of an object that can leave the module.
#[cfg_attr(target_arch = "wasm32", derive(spacetimedb::SpacetimeType))]
#[derive(Debug)]
pub struct VisiblePiece {
    pub id: u32,
    pub table_id: u32,
    pub owner: u32,
    pub version: u32,
    pub pose: Pose,
    pub kind: String,
    pub title: String,
    pub side: String,
    pub parent: u32,
    pub value: i32,
    pub shared_with: Vec<String>,
}

impl VisiblePiece {
    #[must_use]
    pub fn project(
        id: u32,
        table_id: u32,
        piece: &Piece,
        viewer: u32,
        seats: &BTreeMap<u32, String>,
        pieces: &BTreeMap<u32, Piece>,
    ) -> Option<Self> {
        if !seats.contains_key(&viewer) || !seats.contains_key(&piece.owner) {
            return None;
        }
        let mut result = Self {
            id,
            table_id,
            owner: piece.owner,
            // A private reveal must not change the back seen by other players.
            version: if viewer == piece.owner {
                piece.version
            } else {
                0
            },
            pose: piece.pose,
            kind: String::new(),
            title: String::new(),
            side: "up".into(),
            parent: 0,
            value: 0,
            shared_with: Vec::new(),
        };
        match &piece.content {
            Content::Card(Card {
                title,
                side,
                viewers,
            }) => {
                let permitted = viewer == piece.owner || viewers.contains(&viewer);
                if *side == Side::Hand && !permitted {
                    return None;
                }
                result.kind = "card".into();
                result.side = side.name().into();
                if permitted || *side == Side::Up {
                    result.title.clone_from(title);
                }
                if viewer == piece.owner {
                    result.shared_with = viewers
                        .iter()
                        .filter_map(|id| seats.get(id).cloned())
                        .collect();
                }
            }
            Content::Token(title) => {
                result.kind = "token".into();
                result.title.clone_from(title);
            }
            Content::Deck(Deck { title, cards }) => {
                result.kind = "deck".into();
                result.title.clone_from(title);
                result.value = i32::try_from(cards.len()).ok()?;
            }
            Content::Counter(Counter { parent, value }) => {
                let root = pieces
                    .get(parent)
                    .filter(|other| other.owner == piece.owner)?;
                if matches!(
                    root.content,
                    Content::Card(Card {
                        side: Side::Hand,
                        ..
                    })
                ) {
                    return None;
                }
                result.pose = root.pose;
                result.kind = "counter".into();
                result.parent = *parent;
                result.value = *value;
            }
        }
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grants_follow_seat_ids_and_never_disclose_the_recipient_list() {
        let mut card = Piece {
            owner: 3,
            version: 1,
            pose: Pose::at(300, 200).unwrap(),
            content: Content::Card(Card {
                title: "copper".into(),
                side: Side::Down,
                viewers: vec![4],
            }),
        };
        let seats = BTreeMap::from([(3, "host".into()), (4, "north".into()), (5, "west".into())]);
        let view = |p: &Piece, id| VisiblePiece::project(1, 2, p, id, &seats, &BTreeMap::new());
        assert!(view(&card, 99).is_none());
        assert_eq!(view(&card, 3).unwrap().shared_with, ["north"]);
        assert_eq!(view(&card, 4).unwrap().title, "copper");
        assert_eq!(view(&card, 4).unwrap().shared_with, Vec::<String>::new());
        assert_eq!(view(&card, 5).unwrap().title, "");
        assert_eq!(view(&card, 3).unwrap().version, 1);
        assert_eq!(view(&card, 4).unwrap().version, 0);
        assert_eq!(view(&card, 5).unwrap().version, 0);
        card.content = Content::Card(Card {
            title: "copper".into(),
            side: Side::Hand,
            viewers: vec![4],
        });
        assert!(view(&card, 5).is_none());
        assert_eq!(view(&card, 4).unwrap().title, "copper");
    }
}
