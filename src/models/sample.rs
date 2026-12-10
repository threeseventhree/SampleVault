use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct Sample {
    pub id: Uuid,
    pub name: String,
    pub path: String,
    pub extension: String,
    pub file_size: u64,
}