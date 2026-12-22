use crate::trusted_http_client::transport_error_kind;

/// Why a reply body could not be read as JSON.
pub(super) enum UnreadableReply {
    /// A 2xx reply with no body, on a status that declares JSON.
    Empty,
    NotJson,
    /// The body read failed. The error has no URL.
    Transport(reqwest::Error),
}

impl UnreadableReply {
    pub(super) fn reason(&self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::NotJson => "not_json",
            Self::Transport(error) => transport_error_kind(error),
        }
    }

    pub(super) fn cause(&self) -> &'static str {
        match self {
            Self::Empty => "the reply body is empty",
            Self::NotJson => "the reply is not valid JSON",
            Self::Transport(_) => "the reply was cut off",
        }
    }
}
