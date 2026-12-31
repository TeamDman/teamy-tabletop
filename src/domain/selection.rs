use super::ObjectRef;
use facet::Facet;

#[derive(Debug, Facet)]
pub struct Selection {
    pub objects: Vec<ObjectRef>,
    pub selection: String,
}

impl Selection {
    pub fn new(objects: Vec<ObjectRef>) -> Self {
        let selection = objects
            .iter()
            .map(|item| format!("{}@{}", item.id, item.version))
            .collect::<Vec<_>>()
            .join(",");
        Self { objects, selection }
    }
}
