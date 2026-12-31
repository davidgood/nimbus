include!(concat!(env!("OUT_DIR"), "/protobuf_generated/generated.rs"));

pub(crate) fn create_folder_request(
    client_handle: i64,
    parent_folder_uid: &str,
    folder_name: &str,
    cancellation_token_source_handle: i64,
) -> Request {
    let mut request = Request::new();

    let mut folder = request.drive_client_create_folder_mut();
    folder.set_client_handle(client_handle);
    folder.set_parent_folder_uid(parent_folder_uid);
    folder.set_folder_name(folder_name);
    folder.set_cancellation_token_source_handle(cancellation_token_source_handle);
    request
}

pub(crate) fn list_folder_request(
    client_handle: i64,
    parent_folder_uid: &str,
    folder_name: &str,
    cancellation_token_source_handle: i64,
    ) -> Request {
        let mut request = Request::new();

        let mut view = request.drive_client_enumerate_nodes_mut();
        view.set_client_handle(client_handle);
        view.set_cancellation_token_source_handle(cancellation_token_source_handle);
        request
    }
