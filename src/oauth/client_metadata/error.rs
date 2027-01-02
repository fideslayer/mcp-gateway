/// Why a client metadata document was not used. The reason is logged, never shown to the browser.
#[derive(Debug)]
pub(crate) enum MetadataError {
    InvalidUrl,
    Lookup,
    NotPublic,
    Request,
    Status,
    Timeout,
    TooLarge,
    InvalidDocument,
}
