//! Web viewer of the spacetime view (docs/matematica/50-tecido-espaco-tempo). The page draws
//! what `portal_core::spacetime::view` computes; it holds no physics of its own beyond the
//! display mapping (log depth for the weak field, metres for the Ellis embedding).

/// Self-contained page: no external scripts, styles or fonts.
pub const HTML: &str = include_str!("spacetime.html");
const PLACEHOLDER: &str = "/*SPACETIME_DATA*/null";

/// The page with `view_json` embedded as its first state. Served live, it then follows
/// `/events`; opened as a file, it shows this snapshot only.
pub fn page(view_json: Option<&str>) -> String {
    // A JSON string cannot contain a raw `</script>` once `</` is escaped.
    let data = view_json.map_or_else(|| "null".to_string(), |j| j.replace("</", "<\\/"));
    HTML.replacen(PLACEHOLDER, &data, 1)
}

#[cfg(test)]
mod tests {
    #[test]
    fn page_embeds_the_state_once_and_escapes_script_end() {
        assert_eq!(super::HTML.matches(super::PLACEHOLDER).count(), 1);
        let page = super::page(Some(r#"{"destination":"</script>"}"#));
        assert!(page.contains(r#"const INITIAL = {"destination":"<\/script>"};"#));
        assert!(!page.contains(super::PLACEHOLDER));
        assert!(super::page(None).contains("const INITIAL = null;"));
        for external in ["http://", "https://", "src=\"//"] {
            assert!(
                !super::HTML.contains(external),
                "external resource: {external}"
            );
        }
    }
}
