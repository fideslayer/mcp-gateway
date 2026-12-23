use super::{GatewayError, refusal_reason::sign_in_message};

impl GatewayError {
    /// What an API client reads: what failed and what to do next.
    pub(in crate::error_reply) fn message(self) -> String {
        let text = match self {
            Self::WrongMethod(method) => {
                return format!(
                    "This address does not take {method} requests. \
                     Check the request method and send it again."
                );
            }
            Self::BadRequest => {
                "The gateway could not read this request. Check the request and send it again."
            }
            Self::NotSignedIn(failure) => sign_in_message(failure),
            Self::Forbidden => {
                "The gateway does not take requests from this host or origin. \
                 Connect with the gateway's published address."
            }
            Self::UnknownAddress => {
                "Nothing is at this address. Check the address and send it again."
            }
            Self::NotAcceptable => {
                "The gateway cannot answer in the format asked for. \
                 Accept application/json and text/event-stream."
            }
            Self::TooLarge => "This request is too large. Send a smaller one.",
            Self::UnsupportedType => {
                "The gateway cannot read this content type. Set Content-Type to application/json \
                 for /mcp, or application/x-www-form-urlencoded for OAuth token requests."
            }
            Self::OtherRefusal => {
                "The gateway could not take this request. Check it and send it again."
            }
            Self::ServerFault => {
                "Something broke on our side. Try again in a moment. \
                 If it repeats, send us the trace code."
            }
        };
        text.to_owned()
    }

    /// What a browser user reads: they cannot change a method or a body.
    pub(in crate::error_reply) fn page_message(self) -> &'static str {
        match self {
            Self::UnknownAddress => "Nothing is at this address. Go to the home page.",
            Self::WrongMethod(_) => {
                "This page cannot be opened directly. Your MCP app uses this address for you."
            }
            Self::TooLarge => "This request was too large. Go back and send less.",
            Self::NotSignedIn(failure) => sign_in_message(failure),
            Self::ServerFault => {
                "Something broke on our side. Try again in a moment. \
                 If it repeats, send us the trace code."
            }
            _ => "Your MCP app uses this address for you. Connect again from the app.",
        }
    }
}
