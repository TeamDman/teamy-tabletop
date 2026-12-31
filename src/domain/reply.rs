use super::Player;
use super::Receipt;
use super::Selection;
use super::Snapshot;

#[derive(Debug)]
pub enum Reply {
    Player(Player),
    State(Snapshot),
    Changed(Receipt),
    Selected(Selection),
}
