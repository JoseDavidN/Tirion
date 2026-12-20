//! Secciones de un documento a las que llevan los enlaces `#…`.

use std::collections::HashMap;

/// Posición del título al que lleva un enlace, entre los títulos del documento.
///
/// Se calcula al pulsar el enlace y no al convertir el documento: Qt tarda
/// mucho en abrir uno con miles de anclas distintas.
pub fn find<'a>(headings: impl IntoIterator<Item = &'a str>, section: &str) -> Option<usize> {
    let wanted = section.to_lowercase();
    let mut seen: HashMap<String, usize> = HashMap::new();
    headings.into_iter().position(|heading| {
        let slug = slug(heading);
        let repeated = seen.entry(slug.clone()).or_default();
        let name = match *repeated {
            0 => slug,
            times => format!("{slug}-{times}"),
        };
        *repeated += 1;
        name == wanted
    })
}

/// Nombre de una sección en los enlaces, con las reglas de GitHub.
fn slug(text: &str) -> String {
    text.trim()
        .chars()
        .filter_map(|character| match character {
            ' ' => Some('-'),
            '-' | '_' => Some(character),
            _ if character.is_alphanumeric() => Some(character),
            _ => None,
        })
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_sections_like_github() {
        assert_eq!(slug("1. ¿Qué es nftables?"), "1-qué-es-nftables");
        assert_eq!(slug("13. Servidor / router"), "13-servidor--router");
        assert_eq!(slug("🎯 Objetivos"), "-objetivos");
        assert_eq!(slug("a_b \"<x>\""), "a_b-x");
    }

    #[test]
    fn finds_repeated_sections() {
        let headings = ["A b", "Otra", "a B", "A b"];
        assert_eq!(find(headings, "a-b"), Some(0));
        assert_eq!(find(headings, "A-B-1"), Some(2));
        assert_eq!(find(headings, "a-b-2"), Some(3));
        assert_eq!(find(headings, "a-b-3"), None);
        assert_eq!(find([], ""), None);
    }
}
