use crate::protocol;
use proton_drive_sys::limit_managed_thread_pool;

/// Set the process-wide thread limit before creating the first SDK client.
pub fn init() -> Result<(), String> {
    // SAFETY: The SDK accepts an integer limit and reports failure as false.
    if unsafe { limit_managed_thread_pool(4) } {
        Ok(())
    } else {
        Err("Failed to limit managed thread pool".into())
    }
}

#[derive(Debug)]
pub struct ProtonApiSession {

}

#[derive(Debug)]
pub struct ProtonDriveClient {
    handle: i64,
    session: ProtonApiSession,
}

impl ProtonDriveClient {

    pub async fn new(session: ProtonApiSession) -> Self {
        Self{ handle: 0, session }
    }
    /// Wrap an existing SDK client handle without taking ownership.
    pub fn from_handle(handle: i64) -> Self {
        Self { handle, session: ProtonApiSession {} }
    }

    /// Build a request for dispatch by the SDK bindings.
    pub fn create_folder_request(
        &self,
        parent_folder_uid: &str,
        folder_name: &str,
        cancellation: &CancellationTokenSource,
    ) -> protocol::Request {
        protocol::create_folder_request(
            self.handle,
            parent_folder_uid,
            folder_name,
            cancellation.handle,
        )
    }
}

#[derive(Debug)]
pub struct CancellationTokenSource {
    handle: i64,
}

impl CancellationTokenSource {
    /// Wrap an existing SDK cancellation source handle without taking ownership.
    pub fn from_handle(handle: i64) -> Self {
        Self { handle }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fluent_assertions::Should;

    #[test]
    fn create_folder_request_preserves_handles_and_destination() {
        let client = ProtonDriveClient::from_handle(17);
        let cancellation = CancellationTokenSource::from_handle(23);
        let request = client.create_folder_request("parent", "Documents", &cancellation);

        request.has_drive_client_create_folder().should().be_true();
        let folder = request.drive_client_create_folder();
        folder.client_handle().should().be( 17);
        folder.parent_folder_uid().should().be( "parent");
        folder.folder_name().should().be( "Documents");
        folder.cancellation_token_source_handle().should().be(23);
        folder.has_last_modification_time().should().be(false);
    }
}
