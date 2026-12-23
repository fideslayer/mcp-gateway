/// Every OAuth error reply the gateway makes itself.
#[derive(Clone, Copy)]
pub(crate) enum OAuthError {
    NotConfigured,
    InvalidRequest,
    /// RFC 6749 `invalid_request` for a body that is not a form.
    NotAForm,
    /// RFC 6749 `invalid_request` for a body over the size limit.
    TooLarge,
    InvalidClientMetadata,
    InvalidRedirectUri,
    ServerError,
    TemporarilyUnavailable,
}

impl OAuthError {
    pub(crate) const fn code(self) -> &'static str {
        match self {
            Self::NotConfigured => "oauth_not_configured",
            Self::InvalidRequest | Self::NotAForm | Self::TooLarge => "invalid_request",
            Self::InvalidClientMetadata => "invalid_client_metadata",
            Self::InvalidRedirectUri => "invalid_redirect_uri",
            Self::ServerError => "server_error",
            Self::TemporarilyUnavailable => "temporarily_unavailable",
        }
    }

    /// What a browser user reads: they cannot change a header or a body.
    pub(in crate::error_reply) const fn page_description(self) -> &'static str {
        match self {
            Self::NotConfigured | Self::ServerError | Self::TemporarilyUnavailable => {
                self.description()
            }
            Self::TooLarge => "This request was too large. Go back and send less.",
            _ => "Your MCP app uses this address for you. Connect again from the app.",
        }
    }

    /// Fixed text: no request data. RFC 6749 allows no quote or backslash.
    pub(crate) const fn description(self) -> &'static str {
        match self {
            Self::NotConfigured => {
                "Sign-in is not set up on our side. Try again later, or send us the trace code."
            }
            Self::InvalidRequest => {
                "This request is not complete or not valid. Check it and send it again."
            }
            Self::NotAForm => {
                "The body is not a form. Set Content-Type to application/x-www-form-urlencoded."
            }
            Self::TooLarge => "This request is too large. Send a smaller one.",
            Self::InvalidClientMetadata => {
                "The app registration could not be read. Send JSON with a redirect_uris list."
            }
            Self::InvalidRedirectUri => {
                "A redirect address is not accepted. Check the redirect_uris and register again."
            }
            Self::ServerError => "Something broke on our side. Try again in a moment.",
            Self::TemporarilyUnavailable => {
                "We cannot finish this right now. The fault is ours. Try again in a moment."
            }
        }
    }
}
