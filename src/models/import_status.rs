#[derive(Clone, Debug, PartialEq)]
pub enum ImportStatus {
    Idle,
    Scanning,
    Importing,
    Completed(usize),
    Failed(String),
}