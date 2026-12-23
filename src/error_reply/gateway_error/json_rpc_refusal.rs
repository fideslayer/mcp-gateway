/// A POST body the gateway answers with its own JSON-RPC error.
#[derive(Clone, Copy)]
pub(crate) enum JsonRpcRefusal {
    BodyUnreadable,
    NotJson,
    WrongVersion,
}

impl JsonRpcRefusal {
    /// JSON-RPC parse error or invalid request.
    pub(crate) const fn code(self) -> i64 {
        match self {
            Self::BodyUnreadable | Self::NotJson => -32700,
            Self::WrongVersion => -32600,
        }
    }

    pub(crate) const fn message(self) -> &'static str {
        match self {
            Self::BodyUnreadable => {
                "Parse error: the request body could not be read. Send it again."
            }
            Self::NotJson => {
                "Parse error: the request body is not JSON. Send a JSON-RPC 2.0 message."
            }
            Self::WrongVersion => {
                "Invalid Request: jsonrpc must be \"2.0\". Set it and send the message again."
            }
        }
    }
}
