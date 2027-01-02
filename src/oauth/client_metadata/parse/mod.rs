mod client_id_url;
mod document;

#[cfg(test)]
mod client_id_url_tests;
#[cfg(test)]
mod document_tests;

pub(super) use client_id_url::is_metadata_document_url;
pub(super) use document::redirect_uris_for;
