use crate::protocol::ErrorView;
use protobuf_well_known_types::google_protobuf_any_proto::Any as ProtobufAny;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum SocketErrorType {
	/// An unspecified Socket error has occurred.
    SocketError = -1,
	/// The Socket operation succeeded.
	Success = 0,
	/// The overlapped operation was aborted due to the closure of the Socket.
	OperationAborted = 995,
	/// The application has initiated an overlapped operation that cannot be completed immediately.,
	IoPending = 997,
	/// A blocking Socket call was canceled.
	Interrupted = 10004,
	/// An attempt was made to access a Socket in a way that is forbidden by its access permissions.
	AccessDenied = 10013,
	/// An invalid pointer address was detected by the underlying socket provider.
	Fault = 10014,
	/// An invalid argument was supplied to a Socket member.
	InvalidArgument = 10022,
	/// There are too many open sockets in the underlying socket provider.
	TooManyOpenSockets = 10024,
	/// An operation on a nonblocking socket cannot be completed immediately.
	WouldBlock = 10035,
	/// A blocking operation is in progress.
	InProgress = 10036,
	/// The nonblocking Socket already has an operation in progress.
	AlreadyInProgress = 10037,
	/// A Socket operation was attempted on a non-socket.
	NotSocket = 10038,
	/// A required address was omitted from an operation on a Socket.
	DestinationAddressRequired = 10039,
	/// The datagram is too long.
	MessageSize = 10040,
	/// The protocol type is incorrect for this Socket.
	ProtocolType = 10041,
	/// An unknown, invalid, or unsupported option or level was used with a Socket.
	ProtocolOption = 10042,
	/// The protocol is not implemented or has not been configured.
	ProtocolNotSupported = 10043,
	/// The support for the specified socket type does not exist in this address family.
	SocketNotSupported = 10044,
	/// The address family is not supported by the protocol family.
	OperationNotSupported = 10045,
	/// The protocol family is not implemented or has not been configured.
	ProtocolFamilyNotSupported = 10046,
	/// The address family specified is not supported. This error is returned if the IPv6 address family was specified and the IPv6 stack is not installed on the local machine. This error is returned if the IPv4 address family was specified and the IPv4 stack is not installed on the local machine.
	AddressFamilyNotSupported = 10047,
	/// Only one use of an address is normally permitted.
	AddressAlreadyInUse = 10048,
	/// The selected IP address is not valid in this context.
	AddressNotAvailable = 10049,
	/// The network is not available.
	NetworkDown = 10050,
	/// No route to the remote host exists.
	NetworkUnreachable = 10051,
	/// The application tried to set KeepAlive on a connection that has already timed out.
	NetworkReset = 10052,
	/// The connection was aborted by .NET or the underlying socket provider.
	ConnectionAborted = 10053,
	/// The connection was reset by the remote peer.
	ConnectionReset = 10054,
	/// No free buffer space is available for a Socket operation.
	NoBufferSpaceAvailable = 10055,
	/// The Socket is already connected.
	IsConnected = 10056,
	/// The application tried to send or receive data, and the Socket is not connected.
	NotConnected = 10057,
	/// A request to send or receive data was disallowed because the Socket has already been closed.
	Shutdown = 10058,
	/// The connection attempt timed out, or the connected host has failed to respond.
	TimedOut = 10060,
	/// The remote host is actively refusing a connection.
	ConnectionRefused = 10061,
	/// The operation failed because the remote host is down.
	HostDown = 10064,
	/// There is no network route to the specified host.
	HostUnreachable = 10065,
	/// Too many processes are using the underlying socket provider.
	ProcessLimit = 10067,
	/// The network subsystem is unavailable.
	SystemNotReady = 10091,
	/// The version of the underlying socket provider is out of range.
	VersionNotSupported = 10092,
	/// The underlying socket provider has not been initialized.
	NotInitialized = 10093,
	/// A graceful shutdown is in progress.
	Disconnecting = 10101,
	/// The specified class was not found.
	TypeNotFound = 10109,
	/// No such host is known. The name is not an official host name or alias.
	HostNotFound = 11001,
	/// The name of the host could not be resolved. Try again later.
	TryAgain = 11002,
	/// The error is unrecoverable or the requested database cannot be located.
	NoRecovery = 11003,
	/// The requested name or IP address was not found on the name server.
	NoData = 11004,
}

#[derive(Debug)]
pub struct ProtonDriveSdkSocketNetworkError {
	pub message: String,
	pub error_code: i32,
	pub error_type: SocketErrorType,
	pub context: Option<String>,
	pub error_description: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorDomain {
	Undefined,
	SuccessfulCancellation,
	Api,
	Network,
	Transport,
	Serialization,
	Cryptography,
	DataIntegrity,
	BusinessLogic,
	UnknownIo,
	FileSystem,
	Interop,
}

pub trait AdditionalErrorData: fmt::Debug + Send + Sync {
	fn to_protobuf_any(&self) -> Option<ProtobufAny>;
	fn error_description(&self) -> String;
}

#[derive(Debug)]
pub struct ProtonDriveSdkError {
	pub error_type: String,
	pub message: String,
	pub domain: ErrorDomain,
	pub primary_code: Option<i64>,
	pub secondary_code: Option<i64>,
	pub context: Option<String>,
	pub inner_error: Option<Box<Self>>,
	pub additional_error_data: Option<Box<dyn AdditionalErrorData>>,
}


impl fmt::Display for ProtonDriveSdkError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "[{:?}] {}", self.domain, self.message)?;

		if let Some(code) = self.primary_code {
			write!(f, " (code: {})", code)?;
		}

		if let Some(context) = &self.context {
			write!(f, " - {}", context)?;
		}

		Ok(())
	}
}

impl std::error::Error for ProtonDriveSdkError {
	fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
		self.inner_error
			.as_deref()
			.map(|error| error as &dyn std::error::Error)
	}
}

/// Extra error details exactly as the SDK sent them.
#[derive(Debug)]
struct RawErrorData(ProtobufAny);

impl AdditionalErrorData for RawErrorData {
	fn to_protobuf_any(&self) -> Option<ProtobufAny> {
		Some(self.0.clone())
	}

	fn error_description(&self) -> String {
		self.0.type_url().to_string()
	}
}

impl ErrorDomain {
	/// Convert the SDK's wire value. Unknown values become `Undefined`.
	fn from_wire(value: i32) -> Self {
		match value {
			1 => Self::SuccessfulCancellation,
			2 => Self::Api,
			3 => Self::Network,
			4 => Self::Transport,
			5 => Self::Serialization,
			6 => Self::Cryptography,
			7 => Self::DataIntegrity,
			8 => Self::BusinessLogic,
			9 => Self::UnknownIo,
			10 => Self::FileSystem,
			_ => Self::Undefined,
		}
	}
}

impl ProtonDriveSdkError {
	/// A failure in these bindings rather than in the SDK.
	pub(crate) fn interop(message: String) -> Self {
		Self {
			error_type: "Interop".into(),
			message,
			domain: ErrorDomain::Interop,
			primary_code: None,
			secondary_code: None,
			context: None,
			inner_error: None,
			additional_error_data: None,
		}
	}
}

impl From<ErrorView<'_>> for ProtonDriveSdkError {
	fn from(error: ErrorView<'_>) -> Self {
		Self {
			error_type: error.r#type().to_string(),
			message: error.message().to_string(),
			domain: ErrorDomain::from_wire(error.domain().into()),
			primary_code: error.has_primary_code().then(|| error.primary_code()),
			secondary_code: error.has_secondary_code().then(|| error.secondary_code()),
			context: error.has_context().then(|| error.context().to_string()),
			inner_error: error.has_inner_error().then(|| Box::new(error.inner_error().into())),
			additional_error_data: error.has_additional_data().then(|| {
				Box::new(RawErrorData(error.additional_data().to_owned())) as Box<dyn AdditionalErrorData>
			}),
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::protocol::{Error, ErrorDomain as WireDomain};
	use fluent_assertions::Should;

	#[test]
	fn sdk_error_keeps_its_details() {
		let mut wire = Error::new();
		wire.set_type("ApiException");
		wire.set_message("Not found");
		wire.set_domain(WireDomain::Api);
		wire.set_primary_code(404);
		wire.inner_error_mut().set_message("Inner");
		wire.additional_data_mut().set_type_url("type.googleapis.com/test");

		let error = ProtonDriveSdkError::from(wire.as_view());

		error.error_type.as_str().should().be("ApiException");
		error.message.as_str().should().be("Not found");
		error.domain.should().be(ErrorDomain::Api);
		error.primary_code.should().be(Some(404));
		error.secondary_code.should().be(None);
		error.inner_error.unwrap().message.as_str().should().be("Inner");
		error.additional_error_data.unwrap().error_description().as_str().should().be("type.googleapis.com/test");
	}
}
