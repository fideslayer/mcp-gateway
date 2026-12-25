//! What a browser user reads: it says what happened. They cannot change a header
//! or a body, so it never asks for that. Fixed text: no request data.

use super::{GatewayError, OAuthError, SignInFailure, refusal_reason::sign_in_message};

const TOO_LARGE: &str = "This request was too large. Go back and send less.";

impl GatewayError {
    pub(in crate::error_reply) fn page_message(self) -> &'static str {
        match self {
            Self::BadRequest => {
                "The gateway could not read the request for this page. Connect again from the app."
            }
            Self::NotSignedIn(Some(SignInFailure::WorkspaceAccessDenied)) => {
                "This sign-in cannot use the workspace your app asked for. \
                 Choose a workspace you can use in the app, then connect again."
            }
            Self::NotSignedIn(failure) => sign_in_message(failure),
            Self::Forbidden => {
                "The gateway does not take requests from this host or site. \
                 Use the gateway's published address."
            }
            Self::UnknownAddress => "Nothing is at this address. Go to the home page.",
            Self::WrongMethod(_) => {
                "This page cannot be opened directly. Your MCP app uses this address for you."
            }
            Self::NotAcceptable => {
                "The gateway cannot answer in the format your app asked for. \
                 Connect again from the app."
            }
            Self::TooLarge => TOO_LARGE,
            Self::UnsupportedType => {
                "The gateway cannot read the format of this request. Connect again from the app."
            }
            Self::OtherRefusal => {
                "The gateway could not take the request for this page. Connect again from the app."
            }
            Self::ServerFault => {
                "Something broke on our side. Try again in a moment. \
                 If it repeats, send us the trace code."
            }
        }
    }
}

impl OAuthError {
    pub(in crate::error_reply) const fn page_description(self) -> &'static str {
        match self {
            Self::NotConfigured | Self::ServerError | Self::TemporarilyUnavailable => {
                self.description()
            }
            Self::InvalidRequest => {
                "Your app sent a sign-in request that is not complete or not valid. \
                 Connect again from the app."
            }
            Self::NotAForm => {
                "Your app did not send this sign-in request as a form, so it could not be read. \
                 Connect again from the app."
            }
            Self::TooLarge => TOO_LARGE,
            Self::InvalidClientMetadata => {
                "The details your app gave to register could not be read. \
                 Connect again from the app."
            }
            Self::InvalidRedirectUri => {
                "Your app gave a return address that is not accepted. Connect again from the app."
            }
        }
    }
}
