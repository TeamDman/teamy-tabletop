mod decode;
#[cfg(windows)]
mod issued_identity;
mod profile;
#[cfg(windows)]
mod protect;
mod session;

use crate::domain::Operation;
use crate::domain::Player;
use crate::domain::Reply;
use eyre::Result;
use eyre::WrapErr;
use profile::Profile;
use reqwest::Client;
use reqwest::redirect;
use reqwest::retry;
use session::Session;
use std::time::Duration;
use teamy_cancellation::CancellationScope;

pub(crate) async fn execute(
    profile: String,
    test: bool,
    operation: Operation,
    scope: &CancellationScope,
) -> Result<Reply> {
    let profile = Profile::new(profile, test)?;
    let http = Client::builder()
        .no_proxy()
        .redirect(redirect::Policy::none())
        .retry(retry::never())
        .timeout(Duration::from_secs(30))
        .build()
        .wrap_err("could not initialize the local HTTP client")?;
    scope.bail_if_cancelled()?;
    #[cfg(windows)]
    if matches!(operation, Operation::Login) {
        use eyre::ensure;
        use issued_identity::IssuedIdentity;
        ensure!(
            !profile.path()?.try_exists()?,
            "profile already exists, use whoami"
        );
        let data = http
            .post(format!("{}/v1/identity", profile.origin()))
            .send()
            .await?
            .error_for_status()?
            .bytes()
            .await?;
        let key: IssuedIdentity = facet_json::from_slice(&data)
            .map_err(|_private_response| eyre::eyre!("invalid local identity response"))?;
        let session = Session::new(http, &profile, key.token);
        let observed = session.observe().await?;
        ensure!(
            key.identity == observed.identity,
            "server issued an inconsistent identity"
        );
        scope.bail_if_cancelled()?;
        profile.save(session.token())?;
        return Ok(Reply::Player(Player {
            profile: profile.name,
            identity: observed.identity,
        }));
    }
    let session = Session::new(http, &profile, profile.token()?);
    match operation {
        Operation::Login | Operation::Whoami => Ok(Reply::Player(Player {
            profile: profile.name,
            identity: session.observe().await?.identity,
        })),
        Operation::Show => Ok(Reply::State(session.observe().await?)),
        Operation::Select {
            table,
            left,
            top,
            right,
            bottom,
        } => Ok(Reply::Selected(
            session
                .observe()
                .await?
                .select(table, left, top, right, bottom)?,
        )),
        other => session.mutate(other, scope).await.map(Reply::Changed),
    }
}
