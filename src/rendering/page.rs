//! La page d'une évolution : la page compilée, avec ses données à l'intérieur.

use super::page_data::PageData;

/// Produite par `npm run build` dans `web/`.
const COMPILED: &str = include_str!("page.html");

/// Reçoit les données, vide dans la page compilée.
const SLOT: &str = r#"<script type="application/json" id="gigogne-data">"#;

/// Le fichier HTML complet, lisible sans serveur ni Internet.
pub fn render(data: &PageData) -> Result<String, serde_json::Error> {
    // Un nom de fichier peut contenir « </script> » : sans « < », il reste une donnée.
    let json = serde_json::to_string(data)?.replace('<', "\\u003c");
    Ok(COMPILED.replacen(SLOT, &format!("{SLOT}{json}"), 1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rendering::page_data::PageFiles;

    #[test]
    fn a_file_name_cannot_break_out_of_the_data() {
        let hostile = "</script><script>alert(1)</script><!--";
        let data = PageData {
            unmapped: PageFiles {
                added: vec![hostile.into()],
                ..PageFiles::default()
            },
            ..PageData::default()
        };

        let html = render(&data).unwrap();

        let (_, rest) = html.split_once(r#"id="gigogne-data">"#).unwrap();
        let (json, _) = rest.split_once("</script>").unwrap();
        let read: serde_json::Value = serde_json::from_str(json).unwrap();
        assert_eq!(read["unmapped"]["added"][0], hostile);
        assert!(!json.contains('<'), "{json}");
    }
}
