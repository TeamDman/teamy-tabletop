mod add_counter;
mod chat;
mod create;
mod dismiss;
mod draw;
mod face;
mod import_deck;
mod invite;
mod join;
mod login;
mod move_piece;
mod open_table;
mod remove_counter;
mod reveal;
mod revoke;
mod rotate;
mod select;
mod set_counter;
mod show;
mod spawn;
mod transform;
mod whoami;

mod command;
pub mod facet_shape;
pub mod global_args;
pub mod output;
pub mod output_shape;

use crate::client;
use crate::domain::Reply;
use arbitrary::Arbitrary;
use command::Command;
use eyre::Result;
use eyre::WrapErr;
use eyre::eyre;
use facet::Facet;
use figue::FigueBuiltins;
use figue::{self as args};
use global_args::GlobalArgs;
use output::CliOutput;
use std::time::Duration;
use std::time::Instant;
use teamy_cancellation::CancellationScope;
use tokio::runtime::Builder;

/// Share a local tabletop with independently authenticated profiles.
/// Use --profile blue login first. Inspect visible objects and versions with show.
/// `TEAMY_TABLETOP_HOME_DIR` overrides the Windows application data directory.
#[derive(Facet, Arbitrary, Debug)]
pub struct Cli {
    #[facet(flatten)]
    pub global_args: GlobalArgs,
    #[facet(flatten)]
    #[arbitrary(default)]
    pub builtins: FigueBuiltins,
    #[facet(args::subcommand)]
    command: Command,
}

impl Cli {
    pub(crate) fn invoke(self, scope: &CancellationScope) -> Result<CliOutput> {
        let profile = self
            .global_args
            .profile
            .ok_or_else(|| eyre!("supply --profile NAME before the command"))?;
        let test = self.global_args.test_server;
        let operation = self.command.into_request()?;
        let runtime = Builder::new_current_thread()
            .enable_all()
            .build()
            .wrap_err("could not initialize runtime")?;
        let started = Instant::now();
        let result = runtime.block_on(scope.cancellable_scope(|scope| async move {
            client::execute(profile, test, operation, &scope).await
        }));
        if started.elapsed() > Duration::from_secs(1) {
            tracing::warn!(
                elapsed_ms = started.elapsed().as_millis(),
                "local command took over a second"
            );
        }
        Ok(match result? {
            Reply::Player(player) => CliOutput::facet(player),
            Reply::State(snapshot) => CliOutput::facet(snapshot),
            Reply::Changed(receipt) => CliOutput::facet(receipt),
            Reply::Selected(selection) => CliOutput::facet(selection),
        })
    }
}
