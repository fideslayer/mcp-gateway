use reqwest::Url;

/// Form-urlencodes pairs. The base URL is a placeholder; only its query is kept.
pub(super) fn encode_form(fields: &[(String, String)]) -> String {
    let mut url = Url::parse("http://form.invalid/").expect("placeholder URL is valid");
    url.query_pairs_mut().extend_pairs(fields);
    url.query().unwrap_or_default().to_owned()
}
