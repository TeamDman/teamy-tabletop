pub mod cli;
mod client;
mod domain;
pub mod logging_init;
pub mod paths;
#[cfg(windows)]
mod windows_startup;

use crate::cli::Cli;
use crate::cli::output_shape::tabletop_shapes;
use eyre::WrapErr;
use jiff::Timestamp;
use jiff::tz::TimeZone;
use std::env;
use std::io::IsTerminal;
use std::io::{self};
use teamy_cancellation::CtrlCHandler;

/// Version string combining package version, git repository metadata, and build time.
fn version() -> String {
    let built_at = option_env!("BUILD_TIMESTAMP_UNIX")
        .and_then(|value| value.parse::<i64>().ok())
        .and_then(|timestamp| Timestamp::from_second(timestamp).ok())
        .map_or_else(
            || "unknown build time".to_string(),
            |timestamp| {
                timestamp
                    .to_zoned_datetime(TimeZone::system())
                    .strftime("%Y-%m-%d %H:%M:%S %:z")
                    .to_string()
            },
        );

    format!(
        "{} (repo {}, branch {}, rev {}, worktree {}, built {})",
        env!("CARGO_PKG_VERSION"),
        env!("GIT_REPOSITORY_URL"),
        env!("GIT_BRANCH"),
        env!("GIT_REVISION"),
        env!("GIT_WORKTREE_STATUS"),
        built_at,
    )
}

/// Entrypoint for the program.
///
/// # Errors
///
/// This function will return an error if `color_eyre` installation, CLI parsing, logging initialization, command execution, or command output rendering fails.
pub fn main() -> eyre::Result<()> {
    // Install color_eyre for better error reports
    color_eyre::install()?;
    let cancellation_token = CtrlCHandler::default().install()?;

    #[cfg(windows)]
    {
        // Enable ANSI support on Windows
        // This fails in a pipe scenario, so we ignore the error
        let _ = windows_startup::enable_ansi_support();

        // Warn if UTF-8 is not enabled on Windows
        #[cfg(windows)]
        windows_startup::warn_if_utf8_not_enabled();
    };

    // Parse command line arguments using figue
    // unwrap() is figue's intended CLI entry behavior:
    // The driver handles help, completion, shape and parse-error exit codes.
    let version = version();

    let cli: Cli = figue::Driver::new(
        figue::builder::<Cli>()
            .wrap_err("invalid CLI schema")?
            .cli(move |cli| cli.args_os(env::args_os().skip(1)).strict())
            .help(move |help| {
                help.version(version)
                    .include_implementation_source_file(true)
                    .include_implementation_github_url(
                        "TeamDman/teamy-tabletop",
                        env!("GIT_REVISION"),
                    )
            })
            .shape(tabletop_shapes)
            .build(),
    )
    .run()
    .unwrap();

    let _stop_after_duration_thread = cli
        .global_args
        .stop_after
        .start_stop_after_duration_thread(cancellation_token.clone())?;

    // Initialize logging
    logging_init::init_logging(&cli.global_args, cancellation_token.clone())?;

    // Invoke whatever command was requested and render its output once at the top level
    let requested_output_format = cli.global_args.output_format;
    cancellation_token.with_scope(|cancellation| {
        let output = cli.invoke(&cancellation)?;
        cancellation.bail_if_cancelled()?;
        let stdout = io::stdout();
        let output_is_terminal = stdout.is_terminal();
        output.emit_to(
            &mut stdout.lock(),
            requested_output_format,
            output_is_terminal,
            &cancellation,
        )?;
        cancellation.bail_if_cancelled()?;
        Ok(())
    })
}
