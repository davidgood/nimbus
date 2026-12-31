/*
These functions come from the Proton Drive C# SDK:
https://github.com/ProtonDriveApps/sdk/tree/main/client/cs/headers
*/

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ByteArray {
    pub pointer: *const u8,
    pub length: usize,
}

pub type ArrayAction = unsafe extern "C" fn(
    handle: isize,
    array: ByteArray,
);

#[link(name = "proton_drive_sdk")]
unsafe extern "C" {
    pub fn proton_drive_sdk_handle_request(
        request: ByteArray,
        bindings_handle: isize,
        response_action: ArrayAction,
    );

    pub fn proton_drive_sdk_handle_response(
        sdk_handle: isize,
        response: ByteArray,
    );

    pub fn limit_managed_thread_pool(
        max_threads: i32,
    ) -> bool;

    pub fn collect_managed_memory();
}

/*
Simple SDK proof-of-life test
*/
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_sdk_rejects_invalid_thread_pool_limit() {
        // SAFETY: Proton documents that values below 1 are rejected.
        let result = unsafe { limit_managed_thread_pool(0) };

        assert!(!result);
    }
}