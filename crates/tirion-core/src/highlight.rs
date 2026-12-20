//! Separa el código en partes para colorearlo.
//!
//! No analiza la gramática: reconoce comentarios, textos, palabras clave y nombres.
//! Es una ayuda para leer, así que ante la duda deja el texto sin color.

use crate::languages::{Language, Names, Quote};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Plain,
    Comment,
    String,
    Keyword,
    /// Funciones, órdenes y claves.
    Name,
    /// Números, variables, opciones y valores fijos.
    Constant,
}

const CONSTANTS: [&str; 9] = [
    "true",
    "false",
    "null",
    "undefined",
    "nil",
    "None",
    "True",
    "False",
    "NULL",
];

/// Evita recorrer el resto de la línea por cada `${` sin cerrar.
const MAX_VARIABLE_LENGTH: usize = 64;

/// Signos tras los que empieza otra orden.
const COMMAND_SEPARATORS: [char; 7] = ['\n', '|', '&', ';', '(', '{', '`'];

/// Separa el código en partes que, unidas, dan el mismo texto. Tarda en
/// proporción a su tamaño.
pub fn tokenize<'a>(code: &'a str, language: &'static Language) -> Vec<(Kind, &'a str)> {
    let mut scanner = Scanner {
        code,
        language,
        position: 0,
        unclosed_until: vec![0; language.quotes.len()],
        at_line_start: true,
        expects_command: true,
    };
    let mut tokens = Vec::new();
    let mut plain_start = 0;
    while scanner.position < code.len() {
        let start = scanner.position;
        let (kind, length) = scanner.next();
        scanner.position += length;
        if kind != Kind::Plain {
            if plain_start < start {
                tokens.push((Kind::Plain, &code[plain_start..start]));
            }
            tokens.push((kind, &code[start..scanner.position]));
            plain_start = scanner.position;
        }
    }
    if plain_start < code.len() {
        tokens.push((Kind::Plain, &code[plain_start..]));
    }
    tokens
}

struct Scanner<'a> {
    code: &'a str,
    language: &'static Language,
    position: usize,
    /// Por cada tipo de comillas, hasta dónde se sabe que no se cierran. Evita
    /// volver a buscar el cierre en cada una.
    unclosed_until: Vec<usize>,
    at_line_start: bool,
    expects_command: bool,
}

impl Scanner<'_> {
    /// Clase y longitud de la parte siguiente. Siempre avanza.
    fn next(&mut self) -> (Kind, usize) {
        let rest = &self.code[self.position..];
        let Some(first) = rest.chars().next() else {
            return (Kind::Plain, 0);
        };
        if first.is_whitespace() {
            if first == '\n' {
                self.at_line_start = true;
                self.expects_command = true;
            }
            return (Kind::Plain, first.len_utf8());
        }

        if let Some(length) = self.comment(rest) {
            return (Kind::Comment, length);
        }
        let at_line_start = std::mem::replace(&mut self.at_line_start, false);
        if at_line_start && let Names::Keys(separators) = self.language.names {
            if rest.starts_with("- ") {
                self.at_line_start = true; // elemento de una lista de YAML
            }
            // Los archivos con claves `a = b` llevan secciones `[a]`
            if first == '[' && separators == "=" {
                return (Kind::Keyword, line(rest).find(']').map_or(1, |end| end + 1));
            }
            if let Some(length) = key_length(rest, separators) {
                return (Kind::Name, length);
            }
        }
        if let Some(length) = self.quoted(rest) {
            self.expects_command = false;
            let is_key = matches!(self.language.names, Names::Keys(separators)
                if rest[length..].trim_start().starts_with(|c| separators.contains(c)));
            return (if is_key { Kind::Name } else { Kind::String }, length);
        }
        if first == '$'
            && self.language.has_variables
            && let Some(length) = variable_length(rest)
        {
            self.expects_command = false;
            return (Kind::Constant, length);
        }
        if self.is_word(first) {
            return self.word(rest, first);
        }
        self.sign(rest, first)
    }

    fn comment(&self, rest: &str) -> Option<usize> {
        if let Some((open, close)) = self.language.block_comment
            && let Some(content) = rest.strip_prefix(open)
        {
            let length = content.find(close).map(|end| end + close.len());
            return Some(open.len() + length.unwrap_or(content.len()));
        }
        let mark = self
            .language
            .line_comments
            .iter()
            .find(|mark| rest.starts_with(**mark))?;
        // `a#b` y `$#` no son comentarios
        let before = self.code[..self.position].chars().next_back();
        let is_separated = before.is_none_or(char::is_whitespace);
        (mark.len() > 1 || is_separated).then(|| line(rest).len())
    }

    fn quoted(&mut self, rest: &str) -> Option<usize> {
        // En `clave: it's` la comilla es un apóstrofo
        let before = self.code[..self.position].chars().next_back();
        if matches!(self.language.names, Names::Keys(_))
            && before.is_some_and(char::is_alphanumeric)
        {
            return None;
        }
        let quotes = self.language.quotes;
        for (quote, unclosed_until) in quotes.iter().zip(&mut self.unclosed_until) {
            if self.position < *unclosed_until || !rest.starts_with(quote.delimiter) {
                continue;
            }
            match quoted_length(rest, quote) {
                Ok(length) => return Some(length),
                Err(length) => *unclosed_until = self.position + length,
            }
        }
        None
    }

    fn word(&mut self, rest: &str, first: char) -> (Kind, usize) {
        let is_number = first.is_ascii_digit();
        let length = rest
            .find(|c| !self.is_word(c) && !(is_number && c == '.'))
            .unwrap_or(rest.len());
        let (word, after) = rest.split_at(length);

        let is_command = self.language.names == Names::Commands && self.expects_command;
        let is_keyword = self.language.keywords.iter().any(|keyword| {
            *keyword == word || (self.language.ignore_case && keyword.eq_ignore_ascii_case(word))
        });
        if is_keyword {
            // Tras `sudo` o `then` sigue otra orden
            return (Kind::Keyword, length);
        }
        self.expects_command = false;

        let kind = if CONSTANTS.contains(&word) {
            Kind::Constant
        } else if is_command || self.is_name(after) {
            Kind::Name
        } else if is_number {
            Kind::Constant
        } else if self.language.names == Names::Tags && self.follows_tag_start() {
            Kind::Keyword
        } else if self.language.names == Names::Commands && first == '-' && length > 1 {
            Kind::Constant // opción
        } else {
            Kind::Plain
        };
        (kind, length)
    }

    /// Decide por lo que sigue a la palabra.
    fn is_name(&self, after: &str) -> bool {
        match self.language.names {
            // `println!(` es una macro de Rust
            Names::Calls => after.starts_with('(') || after.starts_with("!("),
            Names::Tags => after.starts_with("=\""),
            Names::Commands | Names::Keys(_) => false,
        }
    }

    fn follows_tag_start(&self) -> bool {
        let before = &self.code[..self.position];
        before.ends_with('<') || before.ends_with("</")
    }

    fn sign(&mut self, rest: &str, first: char) -> (Kind, usize) {
        if self.language.names == Names::Commands {
            // `\` anula el signo siguiente o continúa la orden en otra línea
            if first == '\\' {
                let next = rest[1..].chars().next();
                return (Kind::Plain, 1 + next.map_or(0, char::len_utf8));
            }
            // El `$ ` inicial representa la terminal
            let is_prompt = first == '$' && self.expects_command;
            self.expects_command = is_prompt || COMMAND_SEPARATORS.contains(&first);
        }
        (Kind::Plain, first.len_utf8())
    }

    fn is_word(&self, character: char) -> bool {
        character.is_alphanumeric()
            || character == '_'
            || self.language.word_signs.contains(character)
    }
}

/// Primera línea, sin su salto.
fn line(text: &str) -> &str {
    text.split('\n').next().unwrap_or(text)
}

/// Longitud del texto entre comillas con el que empieza `text`. Si no se cierra,
/// el error es la longitud en la que se ha buscado.
fn quoted_length(text: &str, quote: &Quote) -> Result<usize, usize> {
    let bytes = text.as_bytes();
    let delimiter = quote.delimiter.as_bytes();
    let mut index = delimiter.len();
    while index < bytes.len() {
        if quote.escapes && bytes[index] == b'\\' {
            index += 2;
        } else if bytes[index..].starts_with(delimiter) {
            return Ok(index + delimiter.len());
        } else if bytes[index] == b'\n' && !quote.multiline {
            return Err(index);
        } else {
            index += 1;
        }
    }
    Err(text.len())
}

/// Longitud de la clave con la que empieza la línea, si la sigue un separador.
fn key_length(text: &str, separators: &str) -> Option<usize> {
    let length = text.find(|c: char| !c.is_alphanumeric() && !"_-.".contains(c))?;
    let after = text[length..].trim_start_matches([' ', '\t']);
    // `http://…` no es una clave
    let has_separator = after.starts_with(|c| separators.contains(c)) && !after.starts_with("://");
    (length > 0 && has_separator).then_some(length)
}

/// Longitud de `$nombre`, `${nombre}`, `$1` o `$?`.
fn variable_length(text: &str) -> Option<usize> {
    let after = &text[1..];
    if after.starts_with('{') {
        return after
            .char_indices()
            .take(MAX_VARIABLE_LENGTH)
            .take_while(|(_, c)| *c != '\n')
            .find(|(_, c)| *c == '}')
            .map(|(end, _)| end + 2);
    }
    let name = after
        .find(|c: char| !c.is_alphanumeric() && c != '_')
        .unwrap_or(after.len());
    if name > 0 {
        return Some(name + 1);
    }
    after
        .starts_with(['?', '#', '@', '*', '!', '$'])
        .then_some(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages;

    const NAMES: [&str; 19] = [
        "bash", "ps1", "ts", "python", "rust", "cpp", "java", "go", "lua", "sql", "nft", "json",
        "yaml", "toml", "hcl", "css", "http", "nginx", "html",
    ];

    /// Partes con color, como `clase:texto`.
    fn colored(language: &str, code: &str) -> Vec<String> {
        tokenize(code, languages::find(language).unwrap())
            .into_iter()
            .filter(|(kind, _)| *kind != Kind::Plain)
            .map(|(kind, text)| format!("{kind:?}:{text}").replace("Constant", "Const"))
            .collect()
    }

    #[test]
    fn colors_shell() {
        assert_eq!(
            colored(
                "bash",
                "sudo nft -f /etc/x \"$a\" # nota\nX=1; echo a#b $# | wc -l"
            ),
            [
                "Keyword:sudo",
                "Name:nft",
                "Const:-f",
                "String:\"$a\"",
                "Comment:# nota",
                "Name:X",
                "Const:1",
                "Name:echo",
                "Const:$#",
                "Name:wc",
                "Const:-l"
            ]
        );
        // La orden sigue en otra línea, y `\"` no abre un texto
        assert_eq!(
            colored("sh", "$ a \\\n  b \\\" ${c}"),
            ["Name:a", "Const:${c}"]
        );
    }

    #[test]
    fn colors_code() {
        assert_eq!(
            colored("rust", "fn a<'b>(x: &'b str) { c!(\"\\\"\"); } // d"),
            ["Keyword:fn", "Name:c", "String:\"\\\"\"", "Comment:// d"]
        );
        assert_eq!(
            colored("py", "def f(x): # y\n  \"\"\"a\n'b\"\"\"\n  return 1.5"),
            [
                "Keyword:def",
                "Name:f",
                "Comment:# y",
                "String:\"\"\"a\n'b\"\"\"",
                "Keyword:return",
                "Const:1.5"
            ]
        );
        assert_eq!(
            colored("sql", "SELECT count(*) from t where a = 'it''s' -- x"),
            [
                "Keyword:SELECT",
                "Name:count",
                "Keyword:from",
                "Keyword:where",
                "String:'it'",
                "String:'s'",
                "Comment:-- x"
            ]
        );
    }

    #[test]
    fn colors_keys() {
        assert_eq!(
            colored("yaml", "- a-b: it's 5\n  url: http://x/#y\n# z"),
            ["Name:a-b", "Const:5", "Name:url", "Comment:# z"]
        );
        assert_eq!(
            colored("json", "{\"a\": [true, \"b\"]}"),
            ["Name:\"a\"", "Const:true", "String:\"b\""]
        );
        assert_eq!(
            colored("toml", "[x.y]\na = \"b\" # c"),
            ["Keyword:[x.y]", "Name:a", "String:\"b\"", "Comment:# c"]
        );
        assert_eq!(
            colored("html", "<a href=\"b\">c</a><!-- d -->"),
            [
                "Keyword:a",
                "Name:href",
                "String:\"b\"",
                "Keyword:a",
                "Comment:<!-- d -->"
            ]
        );
    }

    #[test]
    fn unclosed_quotes_stay_plain() {
        assert_eq!(
            colored("js", "a 'b\nlet c = 'd'"),
            ["Keyword:let", "String:'d'"]
        );
        assert_eq!(colored("bash", "echo don't\nls"), ["Name:echo", "Name:ls"]);
    }

    #[test]
    fn keeps_all_text() {
        let code = "ñ日 \"á\\\" 'x' `y` $ ${ ${a} [b] /* <!-- <# -- # \\ñ\r\n\t- k: 1.2.ñ = \\";
        for name in NAMES {
            for (start, _) in code.char_indices() {
                let part = &code[start..];
                let tokens = tokenize(part, languages::find(name).unwrap());
                let text: String = tokens.iter().map(|(_, text)| *text).collect();
                assert_eq!(text, part, "{name}");
            }
            assert!(tokenize("", languages::find(name).unwrap()).is_empty());
        }
    }

    #[test]
    fn handles_hostile_code_quickly() {
        let start = std::time::Instant::now();
        for name in NAMES {
            for text in [
                "\"\\", "'", "/*", "${", "[", "a ", "- ", "-", "a=", "\"\" ", "`",
            ] {
                tokenize(&text.repeat(20_000), languages::find(name).unwrap());
            }
        }
        assert!(start.elapsed().as_secs() < 5);
    }
}
