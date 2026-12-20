//! Conversión de Markdown al subconjunto de HTML que admite Qt.
//!
//! El resultado no lleva colores ni medidas: usa clases (`code`, `quote`, `grid`
//! y las de [`color_class`]) a las que la ventana da estilo con la paleta del sistema.

use crate::highlight::{self, Kind};
use crate::html::{self, Align, Element, Token};
use crate::languages;

use pulldown_cmark::{
    Alignment, CodeBlockKind, Event, HeadingLevel, OffsetIter, Options, Parser, Tag, TagEnd,
};

/// Niveles de anidamiento que se dibujan. Qt recorre el documento de forma
/// recursiva y un archivo con miles de niveles agotaría la pila.
const MAX_DEPTH: usize = 12;

/// Documento convertido.
pub struct Rendered {
    /// Todo el texto del documento sale escapado.
    pub html: String,
    /// Posición en el Markdown del `[ ]` de cada tarea dibujada. En el HTML, la
    /// tarea número N lleva el ancla `task-N`.
    pub tasks: Vec<usize>,
}

/// Convierte el documento.
pub fn render(markdown: &str) -> Rendered {
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut renderer = Renderer {
        events: Parser::new_ext(markdown, options).into_offset_iter(),
        html: String::with_capacity(markdown.len() * 3 / 2),
        block_depth: 0,
        inline_depth: 0,
        item_class_at: 0,
        table: Table::default(),
        tasks: Vec::new(),
        open_html: Vec::new(),
        markdown_links: 0,
    };
    renderer.run();
    Rendered {
        html: renderer.html,
        tasks: renderer.tasks,
    }
}

/// Tabla que se está escribiendo.
#[derive(Default)]
struct Table {
    alignments: Vec<Alignment>,
    column: usize,
    in_head: bool,
}

struct Renderer<'a> {
    events: OffsetIter<'a>,
    html: String,
    /// Listas y citas abiertas, incluidas las que no se dibujan.
    block_depth: usize,
    /// Énfasis abiertos, incluidos los que no se dibujan.
    inline_depth: usize,
    /// Posición donde va la clase del último `<li>`, si resulta ser una tarea.
    item_class_at: usize,
    table: Table,
    tasks: Vec<usize>,
    /// Elementos abiertos con HTML del documento. Como máximo, `MAX_DEPTH`.
    open_html: Vec<Element>,
    markdown_links: usize,
}

impl<'a> Renderer<'a> {
    fn run(&mut self) {
        // Cuántos elementos de HTML había al abrir cada bloque de Markdown. Los
        // que se abran dentro se cierran con él, para que siempre encajen
        let mut outer_html = Vec::new();
        while let Some((event, range)) = self.events.next() {
            match event {
                // Estos tres leen también su final
                Event::Start(Tag::CodeBlock(kind)) => self.code_block(&kind),
                Event::Start(Tag::HtmlBlock) => {
                    self.html_block(outer_html.last().copied().unwrap_or(0));
                }
                Event::Start(Tag::Image { dest_url, .. }) => {
                    let alt = self.take_image_text();
                    self.image(&dest_url, &alt, None, None);
                }
                Event::Start(tag) => {
                    outer_html.push(self.open_html.len());
                    self.start(tag);
                }
                Event::End(tag) => {
                    self.close_html(outer_html.pop().unwrap_or(0));
                    self.end(tag);
                }
                Event::Text(text) => push_escaped(&mut self.html, &text),
                Event::InlineHtml(text) => {
                    let outer = outer_html.last().copied().unwrap_or(0);
                    for token in html::tokenize(&text) {
                        self.html_token(&token, outer, false);
                    }
                }
                Event::Code(text) => {
                    self.html.push_str("<code>");
                    push_escaped(&mut self.html, &text);
                    self.html.push_str("</code>");
                }
                Event::SoftBreak => self.html.push('\n'),
                Event::HardBreak => self.html.push_str("<br>"),
                Event::Rule => self.html.push_str("<hr>"),
                Event::TaskListMarker(done) => {
                    let class = if done {
                        " class=\"checked\""
                    } else {
                        " class=\"unchecked\""
                    };
                    if self.block_depth <= MAX_DEPTH {
                        self.html.insert_str(self.item_class_at, class);
                        self.html
                            .push_str(&format!("<a name=\"task-{}\"></a>", self.tasks.len()));
                        self.tasks.push(range.start);
                    }
                }
                // Extensiones que no están activadas
                Event::FootnoteReference(_)
                | Event::InlineMath(_)
                | Event::DisplayMath(_)
                | Event::Html(_) => {}
            }
        }
        self.close_html(0);
    }

    fn start(&mut self, tag: Tag<'a>) {
        match tag {
            Tag::Paragraph => self.html.push_str("<p>"),
            Tag::Heading { level, .. } => {
                self.html.push('<');
                self.html.push_str(heading_name(level));
                self.html.push('>');
            }
            Tag::BlockQuote(_) => {
                self.block_depth += 1;
                self.open_block("<table class=\"quote\" width=\"100%\"><tr><td class=\"quote\">");
            }
            Tag::List(first) => {
                self.block_depth += 1;
                match first {
                    Some(1) => self.open_block("<ol>"),
                    Some(number) => self.open_block(&format!("<ol start=\"{number}\">")),
                    None => self.open_block("<ul>"),
                }
            }
            Tag::Item => {
                self.open_block("<li>");
                self.item_class_at = self.html.len() - 1;
            }
            Tag::Table(alignments) => {
                self.table.alignments = alignments;
                self.html.push_str("<table class=\"grid\">");
            }
            Tag::TableHead => {
                self.table.in_head = true;
                self.table.column = 0;
                self.html.push_str("<tr>");
            }
            Tag::TableRow => {
                self.table.column = 0;
                self.html.push_str("<tr>");
            }
            Tag::TableCell => self.start_cell(),
            Tag::Emphasis => self.open_inline("<em>"),
            Tag::Strong => self.open_inline("<strong>"),
            Tag::Strikethrough => self.open_inline("<s>"),
            Tag::Link { dest_url, .. } => {
                self.markdown_links += 1;
                self.html.push_str("<a href=\"");
                push_escaped(&mut self.html, &dest_url);
                self.html.push_str("\">");
            }
            // Extensiones que no están activadas
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph => self.html.push_str("</p>"),
            TagEnd::Heading(level) => {
                self.html.push_str("</");
                self.html.push_str(heading_name(level));
                self.html.push('>');
            }
            TagEnd::BlockQuote(_) => {
                self.close_block("</td></tr></table>");
                self.block_depth -= 1;
            }
            TagEnd::List(ordered) => {
                self.close_block(if ordered { "</ol>" } else { "</ul>" });
                self.block_depth -= 1;
            }
            TagEnd::Item => self.close_block("</li>"),
            TagEnd::Table => self.html.push_str("</table>"),
            TagEnd::TableHead => {
                self.table.in_head = false;
                self.html.push_str("</tr>");
            }
            TagEnd::TableRow => self.html.push_str("</tr>"),
            TagEnd::TableCell => {
                self.html
                    .push_str(if self.table.in_head { "</th>" } else { "</td>" });
            }
            TagEnd::Emphasis => self.close_inline("</em>"),
            TagEnd::Strong => self.close_inline("</strong>"),
            TagEnd::Strikethrough => self.close_inline("</s>"),
            TagEnd::Link => {
                self.markdown_links -= 1;
                self.html.push_str("</a>");
            }
            _ => {}
        }
    }

    /// Abre una lista, un elemento o una cita. Pasado el límite solo separa líneas.
    fn open_block(&mut self, tag: &str) {
        let visible = self.block_depth <= MAX_DEPTH;
        self.html.push_str(if visible { tag } else { "<br>" });
    }

    fn close_block(&mut self, tag: &str) {
        if self.block_depth <= MAX_DEPTH {
            self.html.push_str(tag);
        }
    }

    fn open_inline(&mut self, tag: &str) {
        self.inline_depth += 1;
        if self.inline_depth <= MAX_DEPTH {
            self.html.push_str(tag);
        }
    }

    fn close_inline(&mut self, tag: &str) {
        if self.inline_depth <= MAX_DEPTH {
            self.html.push_str(tag);
        }
        self.inline_depth -= 1;
    }

    fn start_cell(&mut self) {
        let name = if self.table.in_head { "th" } else { "td" };
        let align = match self.table.alignments.get(self.table.column) {
            Some(Alignment::Center) => "center",
            Some(Alignment::Right) => "right",
            _ => "left",
        };
        self.table.column += 1;
        self.html
            .push_str(&format!("<{name} class=\"grid\" align=\"{align}\">"));
    }

    /// Las imágenes locales se muestran; las remotas quedan como enlace, porque
    /// el visor no accede a la red.
    fn image(&mut self, url: &str, alt: &str, width: Option<u32>, height: Option<u32>) {
        let source = image_source(url);
        if source == ImageSource::Local {
            self.html.push_str("<img src=\"");
            push_escaped(&mut self.html, url);
            self.html.push_str("\" alt=\"");
            push_escaped(&mut self.html, alt);
            self.html.push('"');
            for (name, size) in [("width", width), ("height", height)] {
                if let Some(size) = size {
                    self.html.push_str(&format!(" {name}=\"{size}\""));
                }
            }
            self.html.push('>');
            return;
        }

        let in_link = self.markdown_links > 0 || self.open_html.contains(&html::LINK);
        let text = if alt.is_empty() && source == ImageSource::Web {
            url
        } else {
            alt
        };
        if source == ImageSource::Web && !in_link {
            self.html.push_str("<a href=\"");
            push_escaped(&mut self.html, url);
            self.html.push_str("\">");
            push_escaped(&mut self.html, text);
            self.html.push_str("</a>");
        } else {
            push_escaped(&mut self.html, text);
        }
    }

    /// Bloque de código, con color si se conoce su lenguaje.
    fn code_block(&mut self, kind: &CodeBlockKind) {
        let mut code = String::new();
        for (event, _) in self.events.by_ref() {
            match event {
                Event::Text(text) => code.push_str(&text),
                Event::End(TagEnd::CodeBlock) => break,
                _ => {}
            }
        }
        // El salto final del bloque dibujaría una línea vacía
        let code = code.strip_suffix('\n').unwrap_or(&code);
        let language = match kind {
            // Tras el nombre puede haber opciones: `rust,ignore`, `js {1,3}`
            CodeBlockKind::Fenced(info) => info.split([' ', ',', '{']).next(),
            CodeBlockKind::Indented => None,
        };

        self.html
            .push_str("<table class=\"code\" width=\"100%\"><tr><td class=\"code\"><pre>");
        match language.and_then(languages::find) {
            Some(language) => {
                for (kind, text) in highlight::tokenize(code, language) {
                    self.colored(kind, text);
                }
            }
            None => push_escaped(&mut self.html, code),
        }
        self.html.push_str("</pre></td></tr></table>");
    }

    fn colored(&mut self, kind: Kind, text: &str) {
        let Some(class) = color_class(kind) else {
            return push_escaped(&mut self.html, text);
        };
        self.html.push_str("<span class=\"");
        self.html.push_str(class);
        self.html.push_str("\">");
        push_escaped(&mut self.html, text);
        self.html.push_str("</span>");
    }

    /// Bloque de HTML. Si no tiene nada que se admita, se muestra su código.
    /// `outer` es el de [`Self::html_token`].
    fn html_block(&mut self, outer: usize) {
        let mut source = String::new();
        for (event, _) in self.events.by_ref() {
            match event {
                Event::Html(line) | Event::Text(line) => source.push_str(&line),
                Event::End(TagEnd::HtmlBlock) => break,
                _ => {}
            }
        }

        let tokens = html::tokenize(&source);
        let supported = |token: &Token| matches!(token, Token::Tag(_) | Token::Comment);
        if tokens.iter().any(supported) {
            for token in &tokens {
                self.html_token(token, outer, true);
            }
        } else {
            self.html.push_str("<p>");
            for line in source.lines() {
                push_escaped(&mut self.html, line);
                self.html.push_str("<br>");
            }
            self.html.push_str("</p>");
        }
    }

    /// Escribe una pieza de HTML. `outer` son los elementos que no puede cerrar,
    /// por estar fuera del bloque de Markdown actual.
    fn html_token(&mut self, token: &Token, outer: usize, in_block: bool) {
        let tag = match token {
            Token::Text(text) => return push_escaped_html_text(&mut self.html, text),
            Token::Unsupported(text) => return push_escaped(&mut self.html, text),
            Token::Comment => return,
            Token::Tag(tag) => tag,
        };
        match tag {
            html::Tag::LineBreak => self.html.push_str("<br>"),
            html::Tag::Rule if in_block => self.html.push_str("<hr>"),
            html::Tag::Rule => {}
            html::Tag::Image(image) => self.image(
                &unescape(image.source),
                &unescape(image.alt),
                image.width,
                image.height,
            ),
            html::Tag::Link(url) => {
                let in_link = self.markdown_links > 0 || self.open_html.contains(&html::LINK);
                if !in_link && self.open_html.len() < MAX_DEPTH {
                    self.html.push_str("<a href=\"");
                    push_escaped(&mut self.html, &unescape(url));
                    self.html.push_str("\">");
                    self.open_html.push(html::LINK);
                }
            }
            html::Tag::Open(element, align) => {
                if (in_block || !element.is_block) && self.open_html.len() < MAX_DEPTH {
                    self.open_element(*element, *align);
                }
            }
            html::Tag::Close(element) => {
                let open = self.open_html.iter().rposition(|open| open == element);
                if let Some(index) = open.filter(|index| *index >= outer) {
                    self.close_html(index);
                }
            }
        }
    }

    fn open_element(&mut self, element: Element, align: Option<Align>) {
        self.html.push('<');
        self.html.push_str(element.name);
        if let Some(align) = align.filter(|_| element.is_block) {
            self.html.push_str(&format!(" align=\"{}\"", align.name()));
        }
        self.html.push('>');
        self.open_html.push(element);
    }

    /// Cierra los elementos de HTML abiertos hasta que queden `remaining`.
    fn close_html(&mut self, remaining: usize) {
        while self.open_html.len() > remaining {
            if let Some(element) = self.open_html.pop() {
                self.html.push_str(&format!("</{}>", element.name));
            }
        }
    }

    /// Consume los eventos hasta el final de la imagen y devuelve su texto.
    fn take_image_text(&mut self) -> String {
        let mut text = String::new();
        let mut open_images = 1_usize;
        for (event, _) in self.events.by_ref() {
            match event {
                Event::Start(Tag::Image { .. }) => open_images += 1,
                Event::End(TagEnd::Image) => {
                    open_images -= 1;
                    if open_images == 0 {
                        break;
                    }
                }
                Event::Text(part) | Event::Code(part) => text.push_str(&part),
                Event::SoftBreak | Event::HardBreak => text.push(' '),
                _ => {}
            }
        }
        text
    }
}

#[derive(Debug, PartialEq, Eq)]
enum ImageSource {
    Local,
    Web,
    Unsupported,
}

fn image_source(url: &str) -> ImageSource {
    if url.starts_with("//") {
        return ImageSource::Unsupported;
    }
    // Los dos puntos tras una barra son parte de la ruta, no un esquema
    let scheme = url
        .split_once(':')
        .map(|(scheme, _)| scheme)
        .filter(|scheme| !scheme.contains(['/', '?', '#']));
    match scheme.map(str::to_ascii_lowercase).as_deref() {
        None | Some("file") => ImageSource::Local,
        Some("http" | "https") => ImageSource::Web,
        Some(_) => ImageSource::Unsupported,
    }
}

/// Clase de cada parte del código. `theme.cpp` les da color.
fn color_class(kind: Kind) -> Option<&'static str> {
    match kind {
        Kind::Plain => None,
        Kind::Comment => Some("comment"),
        Kind::String => Some("string"),
        Kind::Keyword => Some("keyword"),
        Kind::Name => Some("name"),
        Kind::Constant => Some("constant"),
    }
}

fn heading_name(level: HeadingLevel) -> &'static str {
    match level {
        HeadingLevel::H1 => "h1",
        HeadingLevel::H2 => "h2",
        HeadingLevel::H3 => "h3",
        HeadingLevel::H4 => "h4",
        HeadingLevel::H5 => "h5",
        HeadingLevel::H6 => "h6",
    }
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

/// Como [`push_escaped`], pero conserva las entidades (`&nbsp;`, `&#8212;`), que Qt
/// convierte en texto. No pueden formar etiquetas.
fn push_escaped_html_text(html: &mut String, text: &str) {
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        push_escaped(html, &rest[..start]);
        rest = &rest[start..];
        let length = entity_length(rest);
        if length > 0 {
            html.push_str(&rest[..length]);
        } else {
            html.push_str("&amp;");
        }
        rest = &rest[length.max(1)..];
    }
    push_escaped(html, rest);
}

/// Longitud de la entidad con la que empieza el texto, o cero si no lo es.
fn entity_length(text: &str) -> usize {
    const MAX_NAME: usize = 32;
    let name = text[1..]
        .bytes()
        .take(MAX_NAME)
        .take_while(|byte| byte.is_ascii_alphanumeric() || *byte == b'#')
        .count();
    if name > 0 && text.as_bytes().get(name + 1) == Some(&b';') {
        name + 2
    } else {
        0
    }
}

/// Interpreta en un atributo las entidades que se usan en direcciones y textos.
fn unescape(value: &str) -> String {
    value
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn to_html(markdown: &str) -> String {
        render(markdown).html
    }

    #[test]
    fn renders_empty_document() {
        assert_eq!(to_html(""), "");
    }

    #[test]
    fn renders_headings_and_inline_styles() {
        assert_eq!(
            to_html("## Uno\n\n**a** *b* ~~c~~ `d<e`"),
            "<h2>Uno</h2><p><strong>a</strong> <em>b</em> <s>c</s> <code>d&lt;e</code></p>"
        );
    }

    #[test]
    fn escapes_unsupported_html() {
        let html = to_html("a <x onclick=\"y\">b</x> & c\n\n<script>\nalert(1)\n</script>");
        assert!(html.contains("&lt;x onclick=&quot;y&quot;&gt;b&lt;/x&gt; &amp; c"));
        assert!(html.contains("&lt;script&gt;<br>alert(1)<br>"));
        assert!(!html.contains("<script"));
        // Mezclado con etiquetas admitidas, tampoco se interpreta
        let html = to_html("<p><iframe src=\"x\"></iframe></p>");
        assert_eq!(
            html,
            "<p>&lt;iframe src=&quot;x&quot;&gt;&lt;/iframe&gt;</p>"
        );
    }

    #[test]
    fn renders_readme_header() {
        let html = to_html(
            "<h1 align=\"center\">\n  <img src=\"a.svg\" width=\"160\" onload=\"x\"><br>\n  T\n</h1>\n\nfin",
        );
        assert_eq!(
            html,
            "<h1 align=\"center\">\n  <img src=\"a.svg\" alt=\"\" width=\"160\"><br>\n  T\n</h1>\n<p>fin</p>"
        );
    }

    #[test]
    fn drops_unknown_attributes() {
        assert_eq!(
            to_html("<b class=\"code\" name=\"task-0\" style=\"x\">a</b>"),
            "<p><strong>a</strong></p>"
        );
        assert_eq!(to_html("a <!-- nota --> b"), "<p>a  b</p>");
        assert_eq!(
            to_html("<a href='a&amp;b\"' onclick='x'>c</a>"),
            "<p><a href=\"a&amp;b&quot;\">c</a></p>"
        );
    }

    #[test]
    fn html_wraps_markdown() {
        assert_eq!(
            to_html("<div align=center>\n\n**a**\n\n</div>\n\nb"),
            "<div align=\"center\">\n<p><strong>a</strong></p></div>\n<p>b</p>"
        );
    }

    #[test]
    fn always_closes_html_in_its_place() {
        // Sin cerrar, dentro de un párrafo, y cierre suelto
        assert_eq!(
            to_html("<b>a *<i>b*</i> c\n\nd</b>"),
            "<p><strong>a <em><em>b</em></em> c</strong></p><p>d</p>"
        );
        // Un cierre dentro de una lista no cierra lo de fuera
        assert_eq!(
            to_html("<div>\n\n- a\n\n  </div>\n\nb"),
            "<div>\n<ul><li><p>a</p>\n</li></ul><p>b</p></div>"
        );
        let html = to_html(&"<div>\n\n<b>x ".repeat(500));
        for name in ["div", "strong"] {
            let open = html.matches(&format!("<{name}>")).count();
            assert_eq!(open, html.matches(&format!("</{name}>")).count());
        }
        assert!(html.matches("<div>").count() <= MAX_DEPTH);
    }

    #[test]
    fn html_images_stay_offline() {
        let html = to_html("<img src=\"https://example.com/a.png\" alt=\"logo\">");
        assert!(!html.contains("<img"));
        assert!(html.contains("<a href=\"https://example.com/a.png\">logo</a>"));
        // Insignias: la imagen remota va dentro de otro enlace
        assert_eq!(
            to_html("[![ci](https://example.com/ci.svg)](https://example.com)"),
            "<p><a href=\"https://example.com\">ci</a></p>"
        );
    }

    #[test]
    fn keeps_entities_in_html_text() {
        let html = to_html("<p>a&nbsp;b &lt;b&gt; &#8212; & c &x</p>");
        assert_eq!(html, "<p>a&nbsp;b &lt;b&gt; &#8212; &amp; c &amp;x</p>");
    }

    #[test]
    fn escapes_link_destination() {
        assert_eq!(to_html("[x](<a\"b>)"), "<p><a href=\"a&quot;b\">x</a></p>");
    }

    #[test]
    fn renders_nested_lists_and_start_number() {
        assert_eq!(
            to_html("3. a\n   - b\n4. c"),
            "<ol start=\"3\"><li>a<ul><li>b</li></ul></li><li>c</li></ol>"
        );
    }

    #[test]
    fn renders_tasks_in_tight_and_loose_lists() {
        assert_eq!(
            to_html("- [x] a\n- [ ] b\n- c"),
            "<ul><li class=\"checked\"><a name=\"task-0\"></a>a</li>\
             <li class=\"unchecked\"><a name=\"task-1\"></a>b</li><li>c</li></ul>"
        );
        assert!(
            to_html("- [x] a\n\n- [ ] b")
                .contains("<li class=\"checked\"><p><a name=\"task-0\"></a>a")
        );
    }

    #[test]
    fn keeps_code_block_text() {
        let html = to_html("```\nfn a() {\n\n    b::<T>();\n}\n```");
        assert!(html.contains("<pre>fn a() {\n\n    b::&lt;T&gt;();\n}</pre>"));
    }

    #[test]
    fn colors_known_languages() {
        let html = to_html("> ```RUST,ignore\n> let a = \"<b>\";\n> ```");
        assert!(html.contains(
            "<pre><span class=\"keyword\">let</span> a = <span class=\"string\">&quot;&lt;b&gt;&quot;</span>;</pre>"
        ));
        assert!(to_html("```otro\nlet a\n```").contains("<pre>let a</pre>"));
        assert!(to_html("```\n```").contains("<pre></pre>"));
    }

    #[test]
    fn aligns_table_columns() {
        let html = to_html("| a | b | c |\n|---|:-:|--:|\n| 1 | 2 | 3 |");
        assert!(html.contains("<th class=\"grid\" align=\"center\">b</th>"));
        assert!(html.contains("<td class=\"grid\" align=\"left\">1</td>"));
        assert!(html.contains("<td class=\"grid\" align=\"right\">3</td>"));
    }

    #[test]
    fn shows_only_local_images() {
        assert_eq!(
            to_html("![un *gato*](fotos/gato.png)"),
            "<p><img src=\"fotos/gato.png\" alt=\"un gato\"></p>"
        );
        assert_eq!(
            to_html("![logo](https://example.com/a.png)"),
            "<p><a href=\"https://example.com/a.png\">logo</a></p>"
        );
        assert_eq!(to_html("![dato](data:image/png;base64,AA)"), "<p>dato</p>");
    }

    #[test]
    fn classifies_image_urls() {
        assert_eq!(image_source("a/b:c.png"), ImageSource::Local);
        assert_eq!(image_source("FILE:///a.png"), ImageSource::Local);
        assert_eq!(image_source("HTTPS://a/b.png"), ImageSource::Web);
        assert_eq!(image_source("//servidor/b.png"), ImageSource::Unsupported);
    }

    #[test]
    fn limits_nesting() {
        let quotes = to_html(&format!("{}fin", "> ".repeat(5000)));
        assert_eq!(quotes.matches("<table").count(), MAX_DEPTH);
        assert_eq!(quotes.matches("</table>").count(), MAX_DEPTH);
        assert!(quotes.contains("fin"));

        let lists = to_html(&format!("{}fin", "- ".repeat(5000)));
        assert_eq!(lists.matches("<li>").count(), MAX_DEPTH);
        assert_eq!(lists.matches("</li>").count(), MAX_DEPTH);

        let emphasis = to_html(&format!(
            "{}x{}",
            "*a _b ".repeat(500),
            " b_ a*".repeat(500)
        ));
        assert_eq!(
            emphasis.matches("<em>").count(),
            emphasis.matches("</em>").count()
        );
        assert_eq!(emphasis.matches("<em>").count(), MAX_DEPTH);
    }
}
