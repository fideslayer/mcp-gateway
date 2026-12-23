mod client_id_url;
mod document;
mod fetch;
mod public_address;

#[cfg(test)]
mod client_id_url_tests;
#[cfg(test)]
mod document_tests;
#[cfg(test)]
mod fetch_tests;
#[cfg(test)]
mod public_address_tests;

pub(super) use fetch::is_known_client;
