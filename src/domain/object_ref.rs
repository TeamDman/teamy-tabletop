use eyre::Result;
use eyre::WrapErr;
use eyre::ensure;
use eyre::eyre;
use facet::Facet;
use std::str::FromStr;

/// The object version is part of the request, including for multi-select.
#[derive(Facet, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectRef {
    pub id: u32,
    pub version: u32,
}

impl FromStr for ObjectRef {
    type Err = eyre::Report;
    fn from_str(value: &str) -> Result<Self> {
        let (id, version) = value
            .trim()
            .split_once('@')
            .ok_or_else(|| eyre!("selection expects ID@VERSION pairs"))?;
        let id = id.parse().wrap_err("invalid object ID")?;
        let version = version.parse().wrap_err("invalid object version")?;
        ensure!(id > 0 && version > 0, "ID and version must be positive");
        Ok(Self { id, version })
    }
}

#[cfg(test)]
mod tests {
    use super::ObjectRef;
    #[test]
    fn requires_both_parts_of_a_versioned_handle() {
        for bad in ["", "5", "3@", "0@7", "1@0", "-1@1", "1@2@3"] {
            assert_ne!(bad.parse::<ObjectRef>().unwrap_err().to_string(), "");
        }
        assert_eq!(
            " 7@4 ".parse::<ObjectRef>().unwrap(),
            ObjectRef { id: 7, version: 4 }
        );
    }
}
