//! Conversión del documento al subconjunto de HTML que admite Qt.
//!
//! El resultado no lleva colores: los pone la ventana con la paleta del sistema.

/// Convierte el documento en HTML.
///
/// Por ahora muestra el texto tal cual; la fase 2 interpreta el Markdown.
pub fn to_html(markdown: &str) -> String {
    let mut html = String::with_capacity(markdown.len() + 64);
    html.push_str("<pre style=\"white-space: pre-wrap\">");
    push_escaped(&mut html, markdown);
    html.push_str("</pre>");
    html
}

/// Añade texto del documento de forma que nunca se interprete como HTML.
fn push_escaped(html: &mut String, text: &str) {
    for character in text.chars() {
        match character {
            '&' => html.push_str("&amp;"),
            '<' => html.push_str("&lt;"),
            '>' => html.push_str("&gt;"),
            '"' => html.push_str("&quot;"),
            _ => html.push(character),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_document_html() {
        let html = to_html("<img src=\"x\"> & más");
        assert!(html.contains("&lt;img src=&quot;x&quot;&gt; &amp; más"));
    }
}
