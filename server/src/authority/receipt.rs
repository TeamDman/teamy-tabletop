use spacetimedb::SpacetimeType;

#[derive(Debug, SpacetimeType)]
pub(crate) struct Receipt {
    pub id: u32,
    pub error: String,
}

impl From<Result<u32, &'static str>> for Receipt {
    fn from(value: Result<u32, &'static str>) -> Self {
        match value {
            Ok(id) => Self {
                id,
                error: String::new(),
            },
            Err(error) => Self {
                id: 0,
                error: error.to_owned(),
            },
        }
    }
}
