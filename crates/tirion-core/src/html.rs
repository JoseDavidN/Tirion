//! HTML incrustado en el documento: lo separa en piezas y decide qué se admite.
//!
//! Aquí no se genera HTML. `render.rs` reconstruye cada etiqueta admitida solo con
//! los atributos que conoce; lo demás se muestra como texto.

/// Una etiqueta más larga se trata como texto. Evita recorrer el resto del
/// documento por cada `<` sin cerrar.
const MAX_TAG_LENGTH: usize = 4096;
/// Medida máxima que puede pedir una imagen.
const MAX_IMAGE_SIZE: u32 = 4000;

/// Pieza del HTML original.
#[derive(Debug, PartialEq, Eq)]
pub enum Token<'a> {
    Text(&'a str),
    Comment,
    /// Etiqueta admitida.
    Tag(Tag<'a>),
    /// Etiqueta que no se admite, tal como está escrita.
    Unsupported(&'a str),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Tag<'a> {
    Open(Element, Option<Align>),
    Close(Element),
    Link(&'a str),
    Image(Image<'a>),
    LineBreak,
    Rule,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Image<'a> {
    pub source: &'a str,
    pub alt: &'a str,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

/// Elemento admitido, con el nombre que se le da en el HTML de Qt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Element {
    pub name: &'static str,
    /// Los de bloque no pueden ir dentro de un párrafo de Markdown.
    pub is_block: bool,
}

/// El enlace es el único elemento que necesita un atributo para abrirse.
pub const LINK: Element = Element {
    name: "a",
    is_block: false,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

impl Align {
    pub fn name(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        [Self::Left, Self::Center, Self::Right]
            .into_iter()
            .find(|align| value.eq_ignore_ascii_case(align.name()))
    }
}

/// Separa el HTML en piezas. Tarda en proporción al tamaño del texto.
pub fn tokenize(html: &str) -> Vec<Token<'_>> {
    let mut tokens = Vec::new();
    let mut text_start = 0;
    let mut position = 0;
    while let Some(found) = html[position..].find('<') {
        let start = position + found;
        let rest = &html[start..];
        let (token, length) = if rest.starts_with("<!--") {
            let Some(end) = rest.find("-->") else {
                break; // comentario sin cerrar: el resto es texto
            };
            (Token::Comment, end + "-->".len())
        } else if let Some(length) = tag_length(rest) {
            let raw = &rest[..length];
            let token = parse_tag(raw).map_or(Token::Unsupported(raw), Token::Tag);
            (token, length)
        } else {
            position = start + 1;
            continue;
        };
        if text_start < start {
            tokens.push(Token::Text(&html[text_start..start]));
        }
        tokens.push(token);
        position = start + length;
        text_start = position;
    }
    if text_start < html.len() {
        tokens.push(Token::Text(&html[text_start..]));
    }
    tokens
}

/// Longitud de la etiqueta con la que empieza el texto, si está completa.
fn tag_length(html: &str) -> Option<usize> {
    let bytes = html.as_bytes();
    let name_start = if bytes.get(1) == Some(&b'/') { 2 } else { 1 };
    if !bytes.get(name_start)?.is_ascii_alphabetic() {
        return None;
    }
    let mut quote = None;
    for (index, &byte) in bytes.iter().enumerate().take(MAX_TAG_LENGTH).skip(1) {
        match (quote, byte) {
            (None, b'<') => return None, // empieza otra: esta no se cerró
            (None, b'>') => return Some(index + 1),
            (None, b'"' | b'\'') => quote = Some(byte),
            (Some(open), _) if byte == open => quote = None,
            _ => {}
        }
    }
    None
}

/// Interpreta una etiqueta completa, de `<` a `>`.
fn parse_tag(raw: &str) -> Option<Tag<'_>> {
    let inner = raw.strip_prefix('<')?.strip_suffix('>')?;
    if let Some(name) = inner.strip_prefix('/') {
        return element(name.trim()).map(Tag::Close);
    }

    let name_end = inner
        .find(|character: char| !character.is_ascii_alphanumeric())
        .unwrap_or(inner.len());
    let (name, attributes) = inner.split_at(name_end);
    match name.to_ascii_lowercase().as_str() {
        "br" => Some(Tag::LineBreak),
        "hr" => Some(Tag::Rule),
        "a" => Some(Tag::Link(attribute(attributes, "href").unwrap_or(""))),
        "img" => Some(Tag::Image(Image {
            source: attribute(attributes, "src")?,
            alt: attribute(attributes, "alt").unwrap_or(""),
            width: attribute(attributes, "width").and_then(parse_size),
            height: attribute(attributes, "height").and_then(parse_size),
        })),
        "center" => Some(Tag::Open(element(name)?, Some(Align::Center))),
        _ => {
            let align = attribute(attributes, "align").and_then(Align::parse);
            Some(Tag::Open(element(name)?, align))
        }
    }
}

fn element(name: &str) -> Option<Element> {
    let block = |name| Element {
        name,
        is_block: true,
    };
    let inline = |name| Element {
        name,
        is_block: false,
    };
    Some(match name.to_ascii_lowercase().as_str() {
        "h1" => block("h1"),
        "h2" => block("h2"),
        "h3" => block("h3"),
        "h4" => block("h4"),
        "h5" => block("h5"),
        "h6" => block("h6"),
        "p" => block("p"),
        "div" | "center" => block("div"),
        "a" => LINK,
        "strong" | "b" => inline("strong"),
        "em" | "i" => inline("em"),
        "s" | "del" | "strike" => inline("s"),
        "u" | "ins" => inline("u"),
        "code" | "kbd" => inline("code"),
        "sub" => inline("sub"),
        "sup" => inline("sup"),
        _ => return None,
    })
}

/// Valor de un atributo, sin las comillas y sin interpretar entidades.
fn attribute<'a>(mut attributes: &'a str, wanted: &str) -> Option<&'a str> {
    loop {
        attributes = attributes.trim_start_matches(|c: char| c.is_ascii_whitespace() || c == '/');
        if attributes.is_empty() {
            return None;
        }
        // Al menos un carácter, para avanzar siempre aunque esté mal escrito
        let name_end = attributes
            .char_indices()
            .skip(1)
            .find(|(_, c)| c.is_ascii_whitespace() || matches!(c, '=' | '/'))
            .map_or(attributes.len(), |(index, _)| index);
        let (name, rest) = attributes.split_at(name_end);
        let (value, rest) = match rest.trim_start().strip_prefix('=') {
            Some(value) => split_value(value.trim_start()),
            None => ("", rest),
        };
        if name.eq_ignore_ascii_case(wanted) {
            return Some(value);
        }
        attributes = rest;
    }
}

/// Separa el valor del principio de lo que le sigue.
fn split_value(text: &str) -> (&str, &str) {
    for quote in ['"', '\''] {
        if let Some(quoted) = text.strip_prefix(quote) {
            return quoted.split_once(quote).unwrap_or((quoted, ""));
        }
    }
    let end = text
        .find(|c: char| c.is_ascii_whitespace())
        .unwrap_or(text.len());
    text.split_at(end)
}

fn parse_size(value: &str) -> Option<u32> {
    let size = value.trim().trim_end_matches("px").parse().ok()?;
    (1..=MAX_IMAGE_SIZE).contains(&size).then_some(size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_text_tags_and_comments() {
        assert_eq!(
            tokenize("a<BR/>b<!-- <b> -->c < d<script x='>'>"),
            [
                Token::Text("a"),
                Token::Tag(Tag::LineBreak),
                Token::Text("b"),
                Token::Comment,
                Token::Text("c < d"),
                Token::Unsupported("<script x='>'>"),
            ]
        );
    }

    #[test]
    fn keeps_unfinished_html_as_text() {
        for text in [
            "<b",
            "<!-- sin fin <b>x</b>",
            "<a href=\"x>",
            "<",
            "</",
            "ñ<ñ>",
        ] {
            assert_eq!(tokenize(text), [Token::Text(text)]);
        }
    }

    #[test]
    fn reads_attributes() {
        assert_eq!(attribute(" src='a b' ALT = \"c\"", "alt"), Some("c"));
        assert_eq!(attribute(" data-src=x src=y/z hidden", "src"), Some("y/z"));
        assert_eq!(attribute(" hidden src", "src"), Some(""));
        assert_eq!(attribute(" = \" ñ=", "src"), None);
    }

    #[test]
    fn limits_image_size() {
        assert_eq!(parse_size("160px"), Some(160));
        for value in ["0", "-1", "99999", "50%", "x"] {
            assert_eq!(parse_size(value), None);
        }
    }

    #[test]
    fn handles_hostile_text_quickly() {
        let start = std::time::Instant::now();
        for text in ["<a \"", "<a '\"", "<!--", "<b", "<a x=", "<"] {
            tokenize(&text.repeat(250_000));
        }
        assert!(start.elapsed().as_secs() < 5);
    }
}
