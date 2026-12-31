use super::decode;
use super::profile::Profile;
use crate::domain::Operation;
use crate::domain::Receipt;
use crate::domain::Snapshot;
use eyre::Result;
use eyre::WrapErr;
use eyre::ensure;
use reqwest::Client;
use teamy_cancellation::CancellationScope;

pub(super) struct Session {
    http: Client,
    base: String,
    bearer: String,
}

impl Session {
    pub fn new(http: Client, profile: &Profile, bearer: String) -> Self {
        let base = format!(
            "{}/v1/database/{}/call",
            profile.origin(),
            profile.database()
        );
        Self { http, base, bearer }
    }

    #[cfg(windows)]
    pub fn token(&self) -> &str {
        &self.bearer
    }

    async fn call(&self, name: &str, body: String) -> Result<Vec<u8>> {
        let response = self
            .http
            .post(format!("{}/{name}", self.base))
            .bearer_auth(&self.bearer)
            .header("content-type", "application/json")
            .body(body)
            .send()
            .await
            .wrap_err("local call failed, check show before retrying a mutation")?;
        let status = response.status();
        ensure!(
            status.is_success(),
            "local {name} returned {status}, check the instance, profile and latest state before retrying"
        );
        Ok(response
            .bytes()
            .await
            .wrap_err("reply incomplete, run show to reconcile")?
            .to_vec())
    }

    pub async fn observe(&self) -> Result<Snapshot> {
        decode::snapshot(&self.call("observe", "[]".into()).await?)
    }

    pub async fn mutate(&self, op: Operation, scope: &CancellationScope) -> Result<Receipt> {
        let (name, body) = op.encode()?;
        scope.bail_if_cancelled()?;
        let data = self.call(name, body).await?;
        let (id, error): (u32, String) =
            facet_json::from_slice(&data).wrap_err("invalid server receipt")?;
        ensure!(error.is_empty(), "{name} denied: {error}");
        ensure!(id != 0, "invalid resource ID returned from {name}");
        Ok(Receipt { id })
    }
}
