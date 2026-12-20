//! Conversión de Markdown al subconjunto de HTML que admite Qt.
//!
//! El resultado no lleva colores ni medidas: usa clases (`code`, `quote`, `grid`)
//! a las que la ventana da estilo con la paleta del sistema.

use std::collections::HashMap;

use pulldown_cmark::{Alignment, Event, HeadingLevel, OffsetIter, Options, Parser, Tag, TagEnd};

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
        heading: None,
        slugs: HashMap::new(),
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

/// Título que se está escribiendo.
struct Heading {
    /// Posición del HTML donde va el ancla, que depende del texto completo.
    anchor_at: usize,
    text: String,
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
    heading: Option<Heading>,
    /// Veces que ha salido cada ancla de sección.
    slugs: HashMap<String, usize>,
}

impl<'a> Renderer<'a> {
    fn run(&mut self) {
        while let Some((event, range)) = self.events.next() {
            match event {
                Event::Start(tag) => self.start(tag),
                Event::End(tag) => self.end(tag),
                Event::Text(text) => {
                    self.add_heading_text(&text);
                    push_escaped(&mut self.html, &text);
                }
                Event::InlineHtml(text) => push_escaped(&mut self.html, &text),
                Event::Code(text) => {
                    self.add_heading_text(&text);
                    self.html.push_str("<code>");
                    push_escaped(&mut self.html, &text);
                    self.html.push_str("</code>");
                }
                Event::Html(line) => {
                    push_escaped(&mut self.html, line.trim_end_matches(['\r', '\n']));
                    self.html.push_str("<br>");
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
                Event::FootnoteReference(_) | Event::InlineMath(_) | Event::DisplayMath(_) => {}
            }
        }
    }

    fn start(&mut self, tag: Tag<'a>) {
        match tag {
            Tag::Paragraph | Tag::HtmlBlock => self.html.push_str("<p>"),
            Tag::Heading { level, .. } => {
                self.html.push('<');
                self.html.push_str(heading_name(level));
                self.html.push('>');
                self.heading = Some(Heading {
                    anchor_at: self.html.len(),
                    text: String::new(),
                });
            }
            Tag::BlockQuote(_) => {
                self.block_depth += 1;
                self.open_block("<table class=\"quote\" width=\"100%\"><tr><td class=\"quote\">");
            }
            Tag::CodeBlock(_) => {
                self.html
                    .push_str("<table class=\"code\" width=\"100%\"><tr><td class=\"code\"><pre>");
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
                self.html.push_str("<a href=\"");
                push_escaped(&mut self.html, &dest_url);
                self.html.push_str("\">");
            }
            Tag::Image { dest_url, .. } => self.image(&dest_url),
            // Extensiones que no están activadas
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph | TagEnd::HtmlBlock => self.html.push_str("</p>"),
            TagEnd::Heading(level) => {
                self.insert_heading_anchor();
                self.html.push_str("</");
                self.html.push_str(heading_name(level));
                self.html.push('>');
            }
            TagEnd::BlockQuote(_) => {
                self.close_block("</td></tr></table>");
                self.block_depth -= 1;
            }
            TagEnd::CodeBlock => {
                // El salto final del bloque dibujaría una línea vacía
                if self.html.ends_with('\n') {
                    self.html.pop();
                }
                self.html.push_str("</pre></td></tr></table>");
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
            TagEnd::Link => self.html.push_str("</a>"),
            _ => {}
        }
    }

    fn add_heading_text(&mut self, text: &str) {
        if let Some(heading) = &mut self.heading {
            heading.text.push_str(text);
        }
    }

    /// Pone al título el ancla `section-…` a la que llevan los enlaces `#…`.
    fn insert_heading_anchor(&mut self) {
        let Some(heading) = self.heading.take() else {
            return;
        };
        let mut slug = slug(&heading.text);
        let repeated = self.slugs.entry(slug.clone()).or_default();
        if *repeated > 0 {
            slug.push_str(&format!("-{repeated}"));
        }
        *repeated += 1;
        self.html.insert_str(
            heading.anchor_at,
            &format!("<a name=\"section-{slug}\"></a>"),
        );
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
    fn image(&mut self, url: &str) {
        let alt = self.take_image_text();
        match image_source(url) {
            ImageSource::Local => {
                self.html.push_str("<img src=\"");
                push_escaped(&mut self.html, url);
                self.html.push_str("\" alt=\"");
                push_escaped(&mut self.html, &alt);
                self.html.push_str("\">");
            }
            ImageSource::Web => {
                self.html.push_str("<a href=\"");
                push_escaped(&mut self.html, url);
                self.html.push_str("\">");
                push_escaped(&mut self.html, if alt.is_empty() { url } else { &alt });
                self.html.push_str("</a>");
            }
            ImageSource::Unsupported => push_escaped(&mut self.html, &alt),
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

/// Nombre de una sección en los enlaces, con las reglas de GitHub. Solo contiene
/// letras, números, `-` y `_`.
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
            "<h2><a name=\"section-uno\"></a>Uno</h2><p><strong>a</strong> <em>b</em> <s>c</s> <code>d&lt;e</code></p>"
        );
    }

    #[test]
    fn names_sections_like_github() {
        assert_eq!(slug("1. ¿Qué es `nftables`?"), "1-qué-es-nftables");
        assert_eq!(slug("13. Servidor / router"), "13-servidor--router");
        assert_eq!(slug("🎯 Objetivos"), "-objetivos");
        assert_eq!(slug("a_b \"<x>\""), "a_b-x");

        let html = to_html("# A `b`\n\n# A b\n\n# A b");
        for name in ["section-a-b", "section-a-b-1", "section-a-b-2"] {
            assert!(html.contains(&format!("<a name=\"{name}\"></a>")));
        }
    }

    #[test]
    fn escapes_document_html() {
        let html = to_html("a <b onclick=\"x\">b</b> & c\n\n<script>\nalert(1)\n</script>");
        assert!(html.contains("&lt;b onclick=&quot;x&quot;&gt;b&lt;/b&gt; &amp; c"));
        assert!(html.contains("&lt;script&gt;<br>alert(1)<br>"));
        assert!(!html.contains("<script"));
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
        let html = to_html("```rust\nfn a() {\n\n    b::<T>();\n}\n```");
        assert!(html.contains("<pre>fn a() {\n\n    b::&lt;T&gt;();\n}</pre>"));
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
