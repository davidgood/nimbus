use crate::domain::error::DriveError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq,
    Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DriveItemKind {
    File,
    Directory,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveItem {
    pub id: String,
    pub name: String,
    pub kind: DriveItemKind,
    pub size: Option<u64>,
    pub modified_at: Option<String>,
    pub mime_type: Option<String>,
    pub parent_id: Option<String>,
}

pub trait StorageProvider {
    async fn list_directory(
        &self,
        id: &str,
    ) -> Result<Vec<DriveItem>, DriveError>;

    async fn create_directory(
        &self,
        parent_id: &str,
        name: &str,
    ) -> Result<DriveItem, DriveError>;

    async fn rename(
        &self,
        id: &str,
        name: &str,
    ) -> Result<(), DriveError>;

    async fn trash(
        &self,
        id: &str,
    ) -> Result<(), DriveError>;
}

