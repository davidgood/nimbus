//! Sends requests to the SDK and turns its reply callback into a future.

use crate::error::ProtonDriveSdkError;
use crate::protocol::{Request, Response};
use protobuf::prelude::*;
use protobuf_well_known_types::google_protobuf_any_proto::Any;
use proton_drive_sys::{ByteArray, proton_drive_sdk_handle_request};
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, Waker};

#[derive(Default)]
struct State {
    reply: Option<Vec<u8>>,
    waker: Option<Waker>,
}

/// Shared by the future and the SDK, so either may finish first.
#[derive(Default)]
struct Slot(Mutex<State>);

impl Slot {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Resolves to the raw bytes of the SDK's reply.
///
/// Dropping it ignores the reply; it does not cancel the SDK operation.
struct Reply(Arc<Slot>);

impl Future for Reply {
    type Output = Vec<u8>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut state = self.0.lock();
        if let Some(bytes) = state.reply.take() {
            return Poll::Ready(bytes);
        }
        state.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

/// Create a reply future and the handle that [`on_response`] completes it with.
fn reply_channel() -> (Reply, isize) {
    let slot = Arc::new(Slot::default());
    let handle = Arc::into_raw(Arc::clone(&slot)).expose_provenance() as isize;
    (Reply(slot), handle)
}

/// Receive a reply. The SDK may call this from a .NET thread.
///
/// # Safety
/// `handle` must come from [`reply_channel`] and be used only once. `reply` must
/// be readable for the duration of the call.
unsafe extern "C" fn on_response(handle: isize, reply: ByteArray) {
    // SAFETY: The caller passes back the one reference leaked by `reply_channel`.
    let slot = unsafe { Arc::from_raw(std::ptr::with_exposed_provenance::<Slot>(handle as usize)) };

    // A success without a value is an empty message, which .NET passes as null.
    let bytes = if reply.pointer.is_null() || reply.length == 0 {
        Vec::new()
    } else {
        // SAFETY: Non-null, and pinned by the SDK until this function returns.
        unsafe { std::slice::from_raw_parts(reply.pointer, reply.length) }.to_vec()
    };

    let waker = {
        let mut state = slot.lock();
        state.reply = Some(bytes);
        state.waker.take()
    };
    // Wake after unlocking, because the waker may poll immediately.
    if let Some(waker) = waker {
        waker.wake();
    }
}

fn decode(bytes: &[u8]) -> Result<Option<Any>, ProtonDriveSdkError> {
    let response = Response::parse(bytes)
        .map_err(|error| ProtonDriveSdkError::interop(format!("Invalid SDK response: {error}")))?;

    if response.has_error() {
        return Err(response.error().into());
    }
    Ok(response.has_value().then(|| response.value().to_owned()))
}

/// Send a request to the SDK. Nothing is sent until the future is polled.
///
/// Any handles in the request must be live SDK handles of the expected type.
pub(crate) async fn send(request: Request) -> Result<Option<Any>, ProtonDriveSdkError> {
    let bytes = request.serialize().map_err(|error| {
        ProtonDriveSdkError::interop(format!("Could not serialize SDK request: {error}"))
    })?;

    let (reply, handle) = reply_channel();
    // SAFETY: The SDK parses `bytes` before returning and calls `on_response`
    // exactly once with `handle`.
    unsafe {
        proton_drive_sdk_handle_request(
            ByteArray {
                pointer: bytes.as_ptr(),
                length: bytes.len(),
            },
            handle,
            on_response,
        );
    }
    drop(bytes);

    decode(&reply.await)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::ErrorDomain;
    use fluent_assertions::Should;
    use protobuf_well_known_types::google_protobuf_wrappers_proto::Int64Value;
    use std::pin::pin;
    use std::task::Wake;
    use std::thread::{self, Thread};
    use std::time::{Duration, Instant};

    struct Unpark(Thread);

    impl Wake for Unpark {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }

    fn block_on<F: Future>(future: F) -> F::Output {
        let waker = Arc::new(Unpark(thread::current())).into();
        let mut future = pin!(future);
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Poll::Ready(output) = future.as_mut().poll(&mut Context::from_waker(&waker)) {
                return output;
            }
            let left = deadline.saturating_duration_since(Instant::now());
            assert!(!left.is_zero(), "the SDK did not reply");
            thread::park_timeout(left);
        }
    }

    fn respond(handle: isize, bytes: &[u8]) {
        let reply = ByteArray { pointer: bytes.as_ptr(), length: bytes.len() };
        // SAFETY: Each test uses its handle once, and `bytes` outlives the call.
        unsafe { on_response(handle, reply) };
    }

    #[test]
    fn sdk_creates_cancels_and_frees_a_cancellation_source() {
        let mut create = Request::new();
        create.cancellation_token_source_create_mut();
        let value = block_on(send(create)).unwrap().expect("a handle");
        let source = Int64Value::parse(value.value()).unwrap().value();
        source.should().not_be(0);

        let mut cancel = Request::new();
        cancel.cancellation_token_source_cancel_mut().set_cancellation_token_source_handle(source);
        block_on(send(cancel)).unwrap().is_none().should().be_true();

        let mut free = Request::new();
        free.cancellation_token_source_free_mut().set_cancellation_token_source_handle(source);
        block_on(send(free)).unwrap().is_none().should().be_true();
    }

    #[test]
    fn sdk_errors_are_returned() {
        let error = block_on(send(Request::new())).unwrap_err();
        error.message.contains("Unknown request type").should().be_true();
    }

    #[test]
    fn reply_from_another_thread_wakes_the_future() {
        let (reply, handle) = reply_channel();
        let sender = thread::spawn(move || {
            thread::sleep(Duration::from_millis(50));
            respond(handle, b"reply");
        });
        block_on(reply).should().be(b"reply".to_vec());
        sender.join().unwrap();
    }

    #[test]
    fn reply_after_the_future_is_dropped_releases_the_slot() {
        let (reply, handle) = reply_channel();
        let slot = Arc::downgrade(&reply.0);
        drop(reply);
        slot.upgrade().is_some().should().be_true();
        respond(handle, b"late");
        slot.upgrade().is_none().should().be_true();
    }

    #[test]
    fn null_reply_is_a_success_without_a_value() {
        let (reply, handle) = reply_channel();
        // SAFETY: The handle is used once, and a null reply is never read.
        unsafe { on_response(handle, ByteArray { pointer: std::ptr::null(), length: 0 }) };
        decode(&block_on(reply)).unwrap().is_none().should().be_true();
    }

    #[test]
    fn malformed_reply_is_an_interop_error() {
        let error = decode(&[0xff]).unwrap_err();
        error.domain.should().be(ErrorDomain::Interop);
    }
}
