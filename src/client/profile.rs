use eyre::Result;
use eyre::ensure;
#[cfg(windows)]
use std::path::PathBuf;

/// A local selector, never an authority claim on the wire.
#[derive(Debug)]
pub(super) struct Profile {
    pub name: String,
    pub test: bool,
}

impl Profile {
    pub fn new(name: String, test: bool) -> Result<Self> {
        ensure!(
            !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
            "profile names use lowercase ASCII letters, digits and hyphens"
        );
        Ok(Self { name, test })
    }

    pub fn origin(&self) -> &'static str {
        if self.test {
            "http://127.0.0.1:6179"
        } else {
            "http://127.0.0.1:6177"
        }
    }

    pub fn database(&self) -> &'static str {
        if self.test {
            "teamy-tabletop-test"
        } else {
            "teamy-tabletop-dev"
        }
    }

    #[cfg(windows)]
    pub fn path(&self) -> Result<PathBuf> {
        use crate::paths::AppHome;
        let home = AppHome::resolve()?;
        ensure!(home.is_absolute(), "use an absolute profile home");
        Ok(home
            .join("profiles")
            .join(self.database())
            .join(format!("seat-{}.profile", self.name)))
    }

    #[cfg(windows)]
    pub fn save(&self, token: &str) -> Result<()> {
        use super::protect::protect;
        use eyre::Context;
        use std::fs::File;
        use std::fs::{self};
        use std::io::Write;
        let path = self.path()?;
        let bytes = protect(token.as_bytes(), &self.binding(), true)?;
        fs::create_dir_all(
            path.parent()
                .ok_or_else(|| eyre::eyre!("no profile directory"))?,
        )?;
        let mut file = File::create_new(path)
            .wrap_err("could not create profile, existing profiles are never overwritten")?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        Ok(())
    }

    #[cfg(windows)]
    fn binding(&self) -> String {
        format!("{}/{}", self.database(), self.name)
    }

    #[cfg(windows)]
    pub fn token(&self) -> Result<String> {
        use super::protect::protect;
        use eyre::Context;
        use std::fs;
        let bytes = fs::read(self.path()?).wrap_err("could not open profile, run login first")?;
        String::from_utf8(protect(&bytes, &self.binding(), false)?)
            .wrap_err("invalid local profile")
    }

    #[cfg(not(windows))]
    pub fn token(&self) -> Result<String> {
        use eyre::Context;
        use std::env;
        let instance = if self.test { "TEST" } else { "DEV" };
        let suffix = self.name.replace('-', "_").to_ascii_uppercase();
        let key = format!("TEAMY_TABLETOP_{instance}_{suffix}");
        env::var(&key).wrap_err_with(|| format!("supply a local player token with {key}"))
    }
}

#[cfg(test)]
mod tests {
    use super::Profile;
    #[test]
    fn rejects_path_components_and_aliases() {
        for bad in ["", "../blue", "B", "a_b", "a/b", "blue.", "x:y"] {
            assert!(
                Profile::new(bad.into(), false)
                    .unwrap_err()
                    .to_string()
                    .contains("profile names")
            );
        }
        let dev = Profile::new("blue-7".into(), false).unwrap();
        let test = Profile::new("blue-7".into(), true).unwrap();
        assert_ne!(dev.origin(), test.origin());
        assert_ne!(dev.database(), test.database());
    }
}
