//! Figue resolves these output types locally, before credentials or networking.
use super::add_counter;
use super::chat;
use super::create;
use super::dismiss;
use super::draw;
use super::face;
use super::import_deck;
use super::invite;
use super::join;
use super::login;
use super::move_piece;
use super::open_table;
use super::output::OutputFormat;
use super::remove_counter;
use super::reveal;
use super::revoke;
use super::rotate;
use super::select;
use super::set_counter;
use super::show;
use super::spawn;
use super::transform;
use super::whoami;
use crate::domain::Player;
use crate::domain::Receipt;
use crate::domain::Selection;
use crate::domain::Snapshot;
use crate::domain::TableMessage;
use crate::domain::TablePiece;
use crate::domain::TableSeat;
use crate::domain::TableSummary;
use facet::Facet;
use facet::Shape;
use figue::ShapeConfigBuilder;

/// Read operations report data. All write operations return a resource ID.
#[must_use]
pub fn result_shape(input: &'static Shape) -> Option<&'static Shape> {
    let queries = [
        (login::LoginArgs::SHAPE, Player::SHAPE),
        (whoami::WhoamiArgs::SHAPE, Player::SHAPE),
        (show::ShowArgs::SHAPE, Snapshot::SHAPE),
        (select::SelectArgs::SHAPE, Selection::SHAPE),
    ];
    for (request, response) in queries {
        if input.is_shape(request) {
            return Some(response);
        }
    }
    let changes = [
        create::CreateArgs::SHAPE,
        open_table::OpenTableArgs::SHAPE,
        invite::InviteArgs::SHAPE,
        join::JoinArgs::SHAPE,
        dismiss::DismissArgs::SHAPE,
        spawn::SpawnArgs::SHAPE,
        move_piece::MoveArgs::SHAPE,
        transform::TransformArgs::SHAPE,
        rotate::RotateArgs::SHAPE,
        face::FaceArgs::SHAPE,
        reveal::RevealArgs::SHAPE,
        revoke::RevokeArgs::SHAPE,
        import_deck::ImportDeckArgs::SHAPE,
        draw::DrawArgs::SHAPE,
        add_counter::AddCounterArgs::SHAPE,
        set_counter::SetCounterArgs::SHAPE,
        remove_counter::RemoveCounterArgs::SHAPE,
        chat::ChatArgs::SHAPE,
    ];
    changes
        .into_iter()
        .any(|request| input.is_shape(request))
        .then_some(Receipt::SHAPE)
}

/// Let a client discover the seat, piece and message fields without logging in.
#[must_use]
pub fn tabletop_shapes(builder: ShapeConfigBuilder) -> ShapeConfigBuilder {
    builder.resolver(result_shape).shapes([
        TableSummary::SHAPE,
        TableSeat::SHAPE,
        TablePiece::SHAPE,
        TableMessage::SHAPE,
        OutputFormat::SHAPE,
    ])
}
