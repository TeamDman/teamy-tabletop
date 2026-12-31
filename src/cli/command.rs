use super::add_counter::AddCounterArgs;
use super::chat::ChatArgs;
use super::create::CreateArgs;
use super::dismiss::DismissArgs;
use super::draw::DrawArgs;
use super::face::FaceArgs;
use super::import_deck::ImportDeckArgs;
use super::invite::InviteArgs;
use super::join::JoinArgs;
use super::login::LoginArgs;
use super::move_piece::MoveArgs;
use super::open_table::OpenTableArgs;
use super::remove_counter::RemoveCounterArgs;
use super::reveal::RevealArgs;
use super::revoke::RevokeArgs;
use super::rotate::RotateArgs;
use super::select::SelectArgs;
use super::set_counter::SetCounterArgs;
use super::show::ShowArgs;
use super::spawn::SpawnArgs;
use super::transform::TransformArgs;
use super::whoami::WhoamiArgs;
use crate::domain::ObjectRef;
use crate::domain::Operation;
use arbitrary::Arbitrary;
use facet::Facet;

#[derive(Facet, Arbitrary, Debug, PartialEq)]
#[repr(u8)]
pub(super) enum Command {
    /// Create a separate protected local player identity for this profile.
    Login(LoginArgs),
    /// Show this authenticated profile’s public identity for invitations.
    Whoami(WhoamiArgs),
    /// Read the caller’s current tables, seats, visible objects and messages.
    Show(ShowArgs),
    /// Create a lobby and host its first table.
    Create(CreateArgs),
    /// Host another independent table in a lobby you own.
    OpenTable(OpenTableArgs),
    /// Offer a named seat to a guest’s public identity.
    Invite(InviteArgs),
    /// Accept your pending invitation at a table.
    Join(JoinArgs),
    /// Remove a guest and their live objects and reveals, or cancel an invitation.
    Dismiss(DismissArgs),
    /// Create a card or a face-up token at a table.
    Spawn(SpawnArgs),
    /// Move your object to an absolute board position.
    Move(MoveArgs),
    /// Box select your movable objects by their centres.
    Select(SelectArgs),
    /// Rotate a selection around its bounding box centre and shift it as a group.
    Transform(TransformArgs),
    /// Rotate one or more objects together by signed quarter turns.
    Rotate(RotateArgs),
    /// Set up, down or private hand state and clear prior reveals.
    Face(FaceArgs),
    /// Show a hidden card to a named active seat at this table.
    Reveal(RevealArgs),
    /// Withdraw a named seat’s private access to this card.
    Revoke(RevokeArgs),
    /// Import a UTF-8 file with one card title per line, top card first.
    ImportDeck(ImportDeckArgs),
    /// Draw the next card into your own hand.
    Draw(DrawArgs),
    /// Attach a separate counter object to your piece.
    AddCounter(AddCounterArgs),
    /// Update the value on a counter by its own ID.
    SetCounter(SetCounterArgs),
    /// Remove your attached counter by its own ID.
    RemoveCounter(RemoveCounterArgs),
    /// Post a text message to a table where you are seated.
    Chat(ChatArgs),
}

impl Command {
    pub(super) fn into_request(self) -> eyre::Result<Operation> {
        Ok(match self {
            Self::Login(_) => Operation::Login,
            Self::Whoami(_) => Operation::Whoami,
            Self::Show(_) => Operation::Show,
            Self::Create(a) => Operation::Create {
                lobby: a.lobby,
                name: a.name,
                seat: a.seat,
            },
            Self::OpenTable(a) => Operation::OpenTable {
                lobby_id: a.lobby_id,
                name: a.name,
                seat: a.seat,
            },
            Self::Invite(a) => Operation::Invite {
                table: a.table,
                guest: a.guest,
                seat: a.seat,
            },
            Self::Join(a) => Operation::Join { table: a.table },
            Self::Dismiss(a) => Operation::Dismiss {
                table: a.table,
                seat_id: a.seat_id,
            },
            Self::Spawn(a) => Operation::Spawn {
                table: a.table,
                kind: a.kind,
                title: a.title,
                x: a.x,
                y: a.y,
                side: a.side,
            },
            Self::Move(a) => Operation::Move {
                piece: a.piece,
                version: a.version,
                x: a.x,
                y: a.y,
            },
            Self::Select(a) => Operation::Select {
                table: a.table,
                left: a.left,
                top: a.top,
                right: a.right,
                bottom: a.bottom,
            },
            Self::Transform(a) => transform(&a.selection, a.dx, a.dy, a.turns)?,
            Self::Rotate(a) => transform(&a.selection, 0, 0, a.turns)?,
            Self::Face(a) => Operation::Face {
                piece: a.piece,
                version: a.version,
                side: a.side,
            },
            Self::Reveal(a) => Operation::Share {
                piece: a.piece,
                version: a.version,
                seat: a.seat,
                seat_id: a.seat_id,
                grant: true,
            },
            Self::Revoke(a) => Operation::Share {
                piece: a.piece,
                version: a.version,
                seat: a.seat,
                seat_id: a.seat_id,
                grant: false,
            },
            Self::ImportDeck(a) => Operation::ImportDeck {
                table: a.table,
                title: a.title,
                file: a.file,
                x: a.x,
                y: a.y,
            },
            Self::Draw(a) => Operation::Draw {
                piece: a.piece,
                version: a.version,
            },
            Self::AddCounter(a) => Operation::AddCounter {
                piece: a.piece,
                version: a.version,
                value: a.value,
            },
            Self::SetCounter(a) => Operation::SetCounter {
                piece: a.piece,
                version: a.version,
                value: a.value,
            },
            Self::RemoveCounter(a) => Operation::RemoveCounter {
                piece: a.piece,
                version: a.version,
            },
            Self::Chat(a) => Operation::Chat {
                table: a.table,
                text: a.text,
            },
        })
    }
}

fn transform(selection: &str, dx: i32, dy: i32, turns: i32) -> eyre::Result<Operation> {
    Ok(Operation::Transform {
        selection: selection
            .split(',')
            .map(str::parse::<ObjectRef>)
            .collect::<Result<_, _>>()?,
        dx,
        dy,
        turns,
    })
}
