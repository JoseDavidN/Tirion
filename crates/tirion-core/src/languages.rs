//! Lenguajes que se colorean en los bloques de código.
//!
//! Añadir uno es añadir su nombre y su tabla; las reglas están en `highlight.rs`.

/// Lo que distingue a un lenguaje de otro al colorearlo.
pub struct Language {
    /// Marcas de comentario hasta el final de la línea.
    pub line_comments: &'static [&'static str],
    /// Principio y final de los comentarios de varias líneas.
    pub block_comment: Option<(&'static str, &'static str)>,
    /// Se prueban en orden: las comillas triples van antes que las simples.
    pub quotes: &'static [Quote],
    pub keywords: &'static [&'static str],
    pub ignore_case: bool,
    /// Signos que forman parte de una palabra, además de letras, cifras y `_`.
    pub word_signs: &'static str,
    /// `$nombre` y `${nombre}` son variables.
    pub has_variables: bool,
    pub names: Names,
}

/// Qué palabras se destacan como nombres.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Names {
    /// Las que van seguidas de un paréntesis.
    Calls,
    /// La primera de cada orden.
    Commands,
    /// Las del principio de la línea, seguidas de uno de estos signos.
    Keys(&'static str),
    /// Las etiquetas y sus atributos.
    Tags,
}

pub struct Quote {
    pub delimiter: &'static str,
    pub multiline: bool,
    /// La barra invertida anula el carácter siguiente.
    pub escapes: bool,
}

const fn quote(delimiter: &'static str, multiline: bool, escapes: bool) -> Quote {
    Quote {
        delimiter,
        multiline,
        escapes,
    }
}

const PLAIN: Language = Language {
    line_comments: &[],
    block_comment: None,
    quotes: &[quote("\"", false, true), quote("'", false, true)],
    keywords: &[],
    ignore_case: false,
    word_signs: "",
    has_variables: false,
    names: Names::Calls,
};

const C_LIKE: Language = Language {
    line_comments: &["//"],
    block_comment: Some(("/*", "*/")),
    ..PLAIN
};

static SHELL: Language = Language {
    line_comments: &["#"],
    quotes: &[quote("\"", true, true), quote("'", true, false)],
    keywords: &[
        "if", "then", "else", "elif", "fi", "for", "in", "do", "done", "while", "until", "case",
        "esac", "function", "return", "exit", "break", "continue", "local", "export", "set",
        "source", "sudo",
    ],
    word_signs: "-./:~+@%,",
    has_variables: true,
    names: Names::Commands,
    ..PLAIN
};

static POWERSHELL: Language = Language {
    line_comments: &["#"],
    block_comment: Some(("<#", "#>")),
    quotes: &[quote("\"", true, false), quote("'", true, false)],
    keywords: &[
        "if", "else", "elseif", "foreach", "for", "while", "do", "switch", "function", "param",
        "return", "try", "catch", "finally", "throw", "break", "continue", "in",
    ],
    ignore_case: true,
    word_signs: "-.",
    has_variables: true,
    names: Names::Commands,
};

static JAVASCRIPT: Language = Language {
    quotes: &[
        quote("\"", false, true),
        quote("'", false, true),
        quote("`", true, true),
    ],
    keywords: &[
        "abstract",
        "any",
        "as",
        "async",
        "await",
        "boolean",
        "break",
        "case",
        "catch",
        "class",
        "const",
        "continue",
        "declare",
        "default",
        "delete",
        "do",
        "else",
        "enum",
        "export",
        "extends",
        "finally",
        "for",
        "from",
        "function",
        "get",
        "if",
        "implements",
        "import",
        "in",
        "instanceof",
        "interface",
        "keyof",
        "let",
        "namespace",
        "new",
        "number",
        "of",
        "private",
        "property",
        "protected",
        "public",
        "readonly",
        "return",
        "satisfies",
        "set",
        "signal",
        "static",
        "string",
        "super",
        "switch",
        "this",
        "throw",
        "try",
        "type",
        "typeof",
        "unknown",
        "var",
        "void",
        "while",
        "yield",
    ],
    ..C_LIKE
};

static PYTHON: Language = Language {
    line_comments: &["#"],
    quotes: &[
        quote("\"\"\"", true, true),
        quote("'''", true, true),
        quote("\"", false, true),
        quote("'", false, true),
    ],
    keywords: &[
        "and", "as", "assert", "async", "await", "break", "case", "class", "continue", "def",
        "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import", "in",
        "is", "lambda", "match", "nonlocal", "not", "or", "pass", "raise", "return", "self", "try",
        "while", "with", "yield",
    ],
    ..PLAIN
};

static RUST: Language = Language {
    // Sin comilla simple: también marca los tiempos de vida
    quotes: &[quote("\"", true, true)],
    keywords: &[
        "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
        "extern", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut",
        "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "type",
        "unsafe", "use", "where", "while",
    ],
    ..C_LIKE
};

static C: Language = Language {
    keywords: &[
        "auto",
        "bool",
        "break",
        "case",
        "catch",
        "char",
        "class",
        "const",
        "constexpr",
        "continue",
        "default",
        "delete",
        "do",
        "double",
        "else",
        "enum",
        "explicit",
        "extern",
        "float",
        "for",
        "if",
        "include",
        "define",
        "inline",
        "int",
        "long",
        "namespace",
        "new",
        "noexcept",
        "nullptr",
        "operator",
        "override",
        "private",
        "protected",
        "public",
        "return",
        "short",
        "signed",
        "sizeof",
        "static",
        "struct",
        "switch",
        "template",
        "this",
        "throw",
        "try",
        "typedef",
        "typename",
        "union",
        "unsigned",
        "using",
        "virtual",
        "void",
        "volatile",
        "while",
    ],
    ..C_LIKE
};

static JAVA: Language = Language {
    keywords: &[
        "abstract",
        "boolean",
        "break",
        "byte",
        "case",
        "catch",
        "char",
        "class",
        "const",
        "continue",
        "default",
        "do",
        "double",
        "else",
        "enum",
        "extends",
        "final",
        "finally",
        "float",
        "for",
        "if",
        "implements",
        "import",
        "instanceof",
        "int",
        "interface",
        "long",
        "new",
        "package",
        "private",
        "protected",
        "public",
        "record",
        "return",
        "short",
        "static",
        "super",
        "switch",
        "this",
        "throw",
        "throws",
        "try",
        "var",
        "void",
        "while",
    ],
    ..C_LIKE
};

static GO: Language = Language {
    quotes: &[
        quote("\"", false, true),
        quote("'", false, true),
        quote("`", true, false),
    ],
    keywords: &[
        "bool",
        "break",
        "byte",
        "case",
        "chan",
        "const",
        "continue",
        "default",
        "defer",
        "else",
        "error",
        "fallthrough",
        "for",
        "func",
        "go",
        "goto",
        "if",
        "import",
        "int",
        "interface",
        "map",
        "package",
        "range",
        "return",
        "select",
        "string",
        "struct",
        "switch",
        "type",
        "var",
    ],
    ..C_LIKE
};

static LUA: Language = Language {
    line_comments: &["--"],
    block_comment: Some(("--[[", "]]")),
    keywords: &[
        "and", "break", "do", "else", "elseif", "end", "for", "function", "goto", "if", "in",
        "local", "not", "or", "repeat", "return", "then", "until", "while",
    ],
    ..PLAIN
};

static SQL: Language = Language {
    line_comments: &["--"],
    block_comment: Some(("/*", "*/")),
    quotes: &[quote("'", true, false), quote("\"", false, false)],
    keywords: &[
        "add",
        "all",
        "alter",
        "and",
        "as",
        "asc",
        "begin",
        "between",
        "by",
        "cascade",
        "case",
        "check",
        "column",
        "commit",
        "constraint",
        "create",
        "database",
        "default",
        "delete",
        "desc",
        "distinct",
        "drop",
        "else",
        "end",
        "exists",
        "foreign",
        "from",
        "full",
        "grant",
        "group",
        "having",
        "if",
        "in",
        "index",
        "inner",
        "insert",
        "into",
        "is",
        "join",
        "key",
        "left",
        "like",
        "limit",
        "not",
        "offset",
        "on",
        "or",
        "order",
        "outer",
        "primary",
        "references",
        "returning",
        "revoke",
        "right",
        "rollback",
        "select",
        "set",
        "table",
        "then",
        "to",
        "trigger",
        "union",
        "unique",
        "update",
        "user",
        "using",
        "values",
        "view",
        "when",
        "where",
        "with",
    ],
    ignore_case: true,
    ..PLAIN
};

static NFT: Language = Language {
    line_comments: &["#"],
    keywords: &[
        "accept",
        "add",
        "chain",
        "counter",
        "ct",
        "daddr",
        "define",
        "delete",
        "dnat",
        "dport",
        "drop",
        "elements",
        "flags",
        "flush",
        "hook",
        "icmp",
        "icmpv6",
        "iif",
        "iifname",
        "include",
        "inet",
        "insert",
        "ip",
        "ip6",
        "jump",
        "limit",
        "list",
        "log",
        "map",
        "masquerade",
        "meta",
        "oif",
        "oifname",
        "policy",
        "prefix",
        "priority",
        "redirect",
        "reject",
        "return",
        "rule",
        "ruleset",
        "saddr",
        "set",
        "snat",
        "sport",
        "state",
        "table",
        "tcp",
        "type",
        "udp",
    ],
    has_variables: true,
    ..PLAIN
};

static JSON: Language = Language {
    quotes: &[quote("\"", false, true)],
    names: Names::Keys(":"),
    ..C_LIKE
};

static YAML: Language = Language {
    line_comments: &["#"],
    word_signs: "-",
    names: Names::Keys(":"),
    ..PLAIN
};

static INI: Language = Language {
    line_comments: &["#", ";"],
    quotes: &[
        quote("\"\"\"", true, true),
        quote("\"", false, true),
        quote("'", false, false),
    ],
    word_signs: "-",
    has_variables: true,
    names: Names::Keys("="),
    ..PLAIN
};

static HCL: Language = Language {
    line_comments: &["#", "//"],
    block_comment: Some(("/*", "*/")),
    quotes: &[quote("\"", false, true)],
    keywords: &[
        "data",
        "for",
        "in",
        "locals",
        "module",
        "output",
        "provider",
        "resource",
        "terraform",
        "variable",
    ],
    names: Names::Keys("="),
    ..PLAIN
};

static CSS: Language = Language {
    block_comment: Some(("/*", "*/")),
    word_signs: "-",
    names: Names::Keys(":"),
    ..PLAIN
};

static HTTP: Language = Language {
    quotes: &[quote("\"", false, true)],
    keywords: &[
        "GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS", "HTTP",
    ],
    word_signs: "-",
    names: Names::Keys(":"),
    ..PLAIN
};

/// Archivos en los que cada línea empieza por una directiva.
static DIRECTIVES: Language = Language {
    line_comments: &["#"],
    word_signs: "-./:",
    has_variables: true,
    names: Names::Commands,
    ..PLAIN
};

static MARKUP: Language = Language {
    block_comment: Some(("<!--", "-->")),
    quotes: &[quote("\"", true, false)],
    word_signs: "-:",
    names: Names::Tags,
    ..PLAIN
};

/// Lenguaje con ese nombre. `None` si no se colorea.
pub fn find(name: &str) -> Option<&'static Language> {
    Some(match name.to_ascii_lowercase().as_str() {
        "bash" | "sh" | "zsh" | "shell" | "fish" => &SHELL,
        "powershell" | "ps1" | "pwsh" => &POWERSHELL,
        "javascript" | "js" | "jsx" | "mjs" | "typescript" | "ts" | "tsx" | "qml" => &JAVASCRIPT,
        "python" | "py" => &PYTHON,
        "rust" | "rs" => &RUST,
        "c" | "h" | "cpp" | "c++" | "cxx" | "hpp" => &C,
        "java" => &JAVA,
        "go" | "golang" => &GO,
        "lua" => &LUA,
        "sql" | "postgresql" | "mysql" | "sqlite" => &SQL,
        "nft" | "nftables" => &NFT,
        "json" | "jsonc" | "json5" => &JSON,
        "yaml" | "yml" => &YAML,
        "ini" | "toml" | "env" | "dotenv" | "conf" | "desktop" | "systemd" => &INI,
        "hcl" | "terraform" | "tf" => &HCL,
        "css" | "scss" => &CSS,
        "http" => &HTTP,
        "nginx" | "apache" | "dockerfile" | "docker" => &DIRECTIVES,
        "html" | "xml" | "svg" => &MARKUP,
        _ => return None,
    })
}
