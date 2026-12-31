/// The resource changed and the seats whose observations can change.
pub(crate) struct Effect {
    pub table: u32,
    pub id: u32,
    pub recipients: Option<Vec<u32>>,
}

impl Effect {
    pub fn shared(table: u32, id: u32) -> Self {
        Self {
            table,
            id,
            recipients: None,
        }
    }

    pub fn limited(mut self, seats: Vec<u32>) -> Self {
        self.recipients = Some(seats);
        self
    }
}
