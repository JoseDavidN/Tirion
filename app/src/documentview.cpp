#include "documentview.h"

#include "core.h"
#include "theme.h"

#include <QAbstractTextDocumentLayout>
#include <QEvent>
#include <QFileInfo>
#include <QFontInfo>
#include <QGuiApplication>
#include <QImageReader>
#include <QKeyEvent>
#include <QMouseEvent>
#include <QPaintEvent>
#include <QPainter>
#include <QResizeEvent>
#include <QScrollBar>
#include <QTextBlock>
#include <QTextFrame>
#include <QTextTable>
#include <QWheelEvent>

#include <algorithm>
#include <utility>

namespace {

constexpr qreal DocumentMargin = 24;
// Ancho máximo del texto, en caracteres: las líneas más largas cansan al leer.
// Crece con el zoom porque se mide con la letra actual
constexpr int MaxLineCharacters = 100;
constexpr qreal CodeBlockRadius = 10;
constexpr int TaskBoxGap = 4;
constexpr int LinesPerKey = 3;
constexpr int MaxMatches = 1000; // resaltar más haría lenta la ventana
constexpr QLatin1StringView TaskAnchorPrefix("task-"); // lo genera render.rs
constexpr int MaxImageWidth = 1600;
constexpr int MaxImageHeight = 4000;

// Carga la imagen ya reducida: una foto completa ocuparía decenas de MB
QImage loadImage(const QString &path)
{
    // Abrir una tubería bloquearía la ventana
    if (!QFileInfo(path).isFile())
        return {};
    QImageReader reader(path);
    reader.setAutoTransform(true);
    const QSize size = reader.size();
    if (size.width() > MaxImageWidth || size.height() > MaxImageHeight)
        reader.setScaledSize(size.scaled(MaxImageWidth, MaxImageHeight, Qt::KeepAspectRatio));
    return reader.read();
}

// render.rs pone cada bloque de código en una tabla de una celda. Las citas y las
// tablas del documento también usan tablas, pero siempre con algún borde
bool isCodeBlock(const QTextTable &table)
{
    if (table.rows() != 1 || table.columns() != 1)
        return false;
    const QTextTableCellFormat format = table.cellAt(0, 0).format().toTableCellFormat();
    return format.leftBorder() <= 0;
}

void findCodeBlocks(const QTextFrame &parent, QList<QTextTable *> &found)
{
    const QList<QTextFrame *> frames = parent.childFrames();
    for (QTextFrame *frame : frames) {
        auto *table = qobject_cast<QTextTable *>(frame);
        if (table && isCodeBlock(*table))
            found.append(table);
        else
            findCodeBlocks(*frame, found);
    }
}

} // namespace

DocumentView::DocumentView(QWidget *parent)
    : QTextBrowser(parent)
    , m_baseFontSize(QFontInfo(font()).pointSizeF())
{
    setFrameShape(QFrame::NoFrame);
    setOpenLinks(false);
    setUndoRedoEnabled(false);
    viewport()->setAutoFillBackground(false); // el fondo es la tarjeta de la ventana
    document()->setDocumentMargin(DocumentMargin);

    connect(this, &QTextBrowser::anchorClicked, this, [this](const QUrl &url) {
        const bool newTab = QGuiApplication::keyboardModifiers().testFlag(Qt::ControlModifier);
        emit linkClicked(document()->baseUrl().resolved(url), newTab);
    });
    // El destino se ve antes de pulsar
    connect(this, &QTextBrowser::highlighted, this, [this](const QUrl &url) {
        viewport()->setToolTip(url.toDisplayString());
    });
}

void DocumentView::showDocument(const QString &path, const QString &html)
{
    document()->setBaseUrl(QUrl::fromLocalFile(QFileInfo(path).absoluteFilePath()));
    m_path = path;
    m_html = html;
    applyHtml();
}

void DocumentView::refresh(const QString &html)
{
    const int position = verticalScrollBar()->value();
    m_html = html;
    applyHtml();
    scrollTo(position);
}

void DocumentView::setZoom(int percent)
{
    const QTextCursor top = cursorForPosition({0, 0});
    QFont zoomed = font();
    zoomed.setPointSizeF(m_baseFontSize * percent / 100);
    centerText(zoomed, width());
    setFont(zoomed);
    // Todo cambia de altura: se vuelve a la línea que estaba arriba
    if (verticalScrollBar()->value() > 0)
        verticalScrollBar()->setValue(verticalScrollBar()->value() + cursorRect(top).top());
}

void DocumentView::scrollToSection(const QString &section)
{
    if (section.isEmpty()) {
        scrollTo(0);
        return;
    }
    QStringList headings;
    QList<QTextBlock> blocks;
    for (QTextBlock block = document()->begin(); block.isValid(); block = block.next()) {
        if (block.blockFormat().headingLevel() > 0) {
            headings.append(block.text());
            blocks.append(block);
        }
    }
    const qsizetype index = core::findSection(headings, section);
    if (index >= 0)
        scrollTo(qRound(document()->documentLayout()->blockBoundingRect(blocks.at(index)).top()));
}

void DocumentView::scrollTo(int position)
{
    // Qt calcula los documentos largos por partes: se completa si hace falta
    if (verticalScrollBar()->maximum() < position)
        document()->documentLayout()->documentSize();
    verticalScrollBar()->setValue(position);
}

void DocumentView::search(const QString &text)
{
    if (m_searchText.isEmpty())
        m_searchOrigin = cursorForPosition({0, 0}).position(); // lo que se está leyendo
    m_searchText = text;
    findMatches();

    const auto next = std::ranges::find_if(m_matches, [this](const QTextCursor &match) {
        return match.selectionStart() >= m_searchOrigin;
    });
    m_currentMatch = next == m_matches.end() ? 0 : static_cast<int>(next - m_matches.begin());
    stepMatch(0);
}

void DocumentView::stepMatch(int step)
{
    const int count = static_cast<int>(m_matches.size());
    if (count > 0) {
        m_currentMatch = (m_currentMatch + step + count) % count;
        QTextCursor match = m_matches.at(m_currentMatch);
        match.setPosition(match.selectionStart());
        setTextCursor(match);
        ensureCursorVisible();
        if (step != 0)
            m_searchOrigin = match.position();
    }
    highlightMatches();
}

QString DocumentView::searchResult() const
{
    if (m_searchText.isEmpty())
        return {};
    if (m_matches.isEmpty())
        return QStringLiteral("Sin resultados");
    const QString more = m_matches.size() == MaxMatches ? QStringLiteral("+") : QString();
    return QStringLiteral("%1 de %2%3").arg(m_currentMatch + 1).arg(m_matches.size()).arg(more);
}

void DocumentView::findMatches()
{
    m_matches.clear();
    if (m_searchText.isEmpty())
        return;
    // Hacia delante y luego desde el principio: si se llega al máximo, las que se
    // descartan son las más alejadas
    const int origin = std::min(m_searchOrigin, document()->characterCount() - 1);
    QTextCursor match = document()->find(m_searchText, origin);
    while (!match.isNull() && m_matches.size() < MaxMatches) {
        m_matches.append(match);
        match = document()->find(m_searchText, match);
    }
    const qsizetype ahead = m_matches.size();
    match = document()->find(m_searchText);
    while (!match.isNull() && match.selectionStart() < origin && m_matches.size() < MaxMatches) {
        m_matches.append(match);
        match = document()->find(m_searchText, match);
    }
    std::rotate(m_matches.begin(), m_matches.begin() + ahead, m_matches.end());
}

void DocumentView::highlightMatches()
{
    QList<QTextEdit::ExtraSelection> selections;
    selections.reserve(m_matches.size());
    for (const QTextCursor &match : std::as_const(m_matches)) {
        QTextCharFormat format;
        if (selections.size() == m_currentMatch) {
            format.setBackground(palette().color(QPalette::Highlight));
            format.setForeground(palette().color(QPalette::HighlightedText));
        } else {
            format.setBackground(theme::matchBackground(palette()));
        }
        selections.append({match, format});
    }
    setExtraSelections(selections);
}

QVariant DocumentView::loadResource(int type, const QUrl &url)
{
    if (type != QTextDocument::ImageResource || !url.isLocalFile())
        return {};
    const QImage image = loadImage(url.toLocalFile());
    return image.isNull() ? missingImage(url.fileName()) : image;
}

// Aviso en el lugar de una imagen que no se pudo leer
QImage DocumentView::missingImage(const QString &name) const
{
    const QString text = QStringLiteral("[no se pudo mostrar %1]").arg(name);
    const QSize size = fontMetrics().size(Qt::TextSingleLine, text);
    QImage image(size * devicePixelRatio(), QImage::Format_ARGB32_Premultiplied);
    image.setDevicePixelRatio(devicePixelRatio());
    image.fill(Qt::transparent);
    QPainter painter(&image);
    painter.setFont(font());
    painter.setPen(palette().color(QPalette::PlaceholderText));
    painter.drawText(QRect(QPoint(0, 0), size), Qt::AlignCenter, text);
    return image;
}

void DocumentView::changeEvent(QEvent *event)
{
    QTextBrowser::changeEvent(event);
    if (event->type() == QEvent::PaletteChange && !m_html.isEmpty())
        refresh(m_html);
    // La letra del sistema: Qt ya repartió el texto con el ancho anterior
    else if (event->type() == QEvent::FontChange && centerText(font(), width()))
        document()->setTextWidth(viewport()->width());
}

bool DocumentView::event(QEvent *event)
{
    // Qt solo atiende la rueda sobre el texto; también se desplaza desde los márgenes
    if (event->type() == QEvent::Wheel) {
        wheelEvent(static_cast<QWheelEvent *>(event));
        return true;
    }
    return QTextBrowser::event(event);
}

void DocumentView::resizeEvent(QResizeEvent *event)
{
    // También llega el de la zona visible, con su tamaño: se usa siempre el del widget
    centerText(font(), width());
    QTextBrowser::resizeEvent(event);
}

bool DocumentView::centerText(const QFont &font, int width)
{
    // Se estrecha la zona visible y no el documento: así la barra de
    // desplazamiento sigue en el borde. Qt reparte el texto al cambiar el
    // tamaño o la letra, así que el margen se calcula antes, con los valores nuevos
    const int maxWidth = QFontMetrics(font).averageCharWidth() * MaxLineCharacters;
    // Sin contar la barra de desplazamiento: aparece o desaparece según el
    // margen, y el margen no puede depender de ella
    const int side = std::max(0, (width - maxWidth) / 2);
    if (viewportMargins().left() == side)
        return false;
    setViewportMargins(side, 0, side, 0);
    return true;
}

void DocumentView::mousePressEvent(QMouseEvent *event)
{
    m_pressedTask.reset();
    if (event->button() == Qt::LeftButton)
        m_pressedTask = taskAt(event->position().toPoint());
    if (!m_pressedTask)
        QTextBrowser::mousePressEvent(event);
}

void DocumentView::mouseMoveEvent(QMouseEvent *event)
{
    if (!m_pressedTask)
        QTextBrowser::mouseMoveEvent(event);
    const bool overTask = taskAt(event->position().toPoint()).has_value();
    if (overTask)
        viewport()->setCursor(Qt::PointingHandCursor);
    else if (m_overTask)
        viewport()->setCursor(Qt::IBeamCursor);
    m_overTask = overTask;
}

void DocumentView::mouseReleaseEvent(QMouseEvent *event)
{
    if (event->button() == Qt::MiddleButton) {
        const QString link = anchorAt(event->position().toPoint());
        if (!link.isEmpty())
            emit linkClicked(document()->baseUrl().resolved(QUrl(link)), true);
        return;
    }
    if (!m_pressedTask) {
        QTextBrowser::mouseReleaseEvent(event);
        return;
    }
    const std::optional<int> pressed = std::exchange(m_pressedTask, std::nullopt);
    if (taskAt(event->position().toPoint()) == pressed)
        emit taskClicked(*pressed);
}

void DocumentView::wheelEvent(QWheelEvent *event)
{
    if (!event->modifiers().testFlag(Qt::ControlModifier)) {
        QTextBrowser::wheelEvent(event);
        return;
    }
    // Los paneles táctiles envían muchos giros pequeños: se suman hasta un paso
    m_wheelAngle += event->angleDelta().y();
    const int steps = m_wheelAngle / QWheelEvent::DefaultDeltasPerStep;
    m_wheelAngle %= QWheelEvent::DefaultDeltasPerStep;
    if (steps != 0)
        emit zoomRequested(steps);
}

void DocumentView::keyPressEvent(QKeyEvent *event)
{
    QScrollBar *scroll = verticalScrollBar();
    const QString key = event->text();
    if (key == QLatin1String("j")) {
        scroll->setValue(scroll->value() + fontMetrics().height() * LinesPerKey);
    } else if (key == QLatin1String("k")) {
        scroll->setValue(scroll->value() - fontMetrics().height() * LinesPerKey);
    } else if (key == QLatin1String("g")) {
        scroll->setValue(0);
    } else if (key == QLatin1String("G")) {
        document()->documentLayout()->documentSize(); // termina de calcular el final
        scroll->setValue(scroll->maximum());
    } else if (key == QLatin1String("q")) {
        window()->close();
    } else {
        QTextBrowser::keyPressEvent(event);
    }
}

// Número de la tarea cuya casilla está en ese punto de la vista
std::optional<int> DocumentView::taskAt(const QPoint &point) const
{
    const QTextBlock block = cursorForPosition(point).block();
    if (block.blockFormat().marker() == QTextBlockFormat::MarkerType::NoMarker)
        return {};

    // Qt dibuja la casilla a la izquierda de la primera línea
    const QRect textStart = cursorRect(QTextCursor(block));
    const int width = fontMetrics().height() + TaskBoxGap;
    const QRect box(textStart.left() - width, textStart.top(), width, textStart.height());
    if (!box.contains(point))
        return {};

    const QStringList anchors = block.begin().fragment().charFormat().anchorNames();
    for (const QString &anchor : anchors) {
        if (anchor.startsWith(TaskAnchorPrefix))
            return QStringView(anchor).sliced(TaskAnchorPrefix.size()).toInt();
    }
    return {};
}

// Qt no redondea el fondo de una celda: se dibuja aquí, debajo del texto
void DocumentView::paintEvent(QPaintEvent *event)
{
    {
        QPainter painter(viewport());
        painter.setRenderHint(QPainter::Antialiasing);
        painter.setPen(Qt::NoPen);
        painter.setBrush(theme::codeBackground(palette()));
        // Solo los bloques visibles: pedir la posición de los demás obligaría a Qt
        // a calcular el documento entero antes de mostrarlo
        const int firstVisible = cursorForPosition({0, 0}).position();
        const int lastVisible = cursorForPosition(viewport()->rect().bottomRight()).position();
        const QPointF offset(horizontalScrollBar()->value(), verticalScrollBar()->value());
        for (const QTextTable *table : std::as_const(m_codeBlocks)) {
            if (table->lastPosition() < firstVisible)
                continue;
            if (table->firstPosition() > lastVisible)
                break;
            painter.drawRoundedRect(codeBlockRect(*table).translated(-offset),
                                    CodeBlockRadius, CodeBlockRadius);
        }
    }
    QTextBrowser::paintEvent(event);
}

QRectF DocumentView::codeBlockRect(const QTextTable &table) const
{
    const QTextTableCell cell = table.cellAt(0, 0);
    const QAbstractTextDocumentLayout *layout = document()->documentLayout();
    const QRectF text = layout->blockBoundingRect(cell.firstCursorPosition().block())
                            .united(layout->blockBoundingRect(cell.lastCursorPosition().block()));
    const qreal padding = cell.format().toTableCellFormat().leftPadding();
    return text.adjusted(-padding, -padding, padding, padding);
}

void DocumentView::applyHtml()
{
    // Qt solo usa la hoja de estilo al interpretar el HTML
    document()->setDefaultStyleSheet(theme::documentStyleSheet(palette()));
    m_codeBlocks.clear();
    m_matches.clear();
    setExtraSelections({});
    setHtml(m_html);
    findCodeBlocks(*document()->rootFrame(), m_codeBlocks);

    if (!m_searchText.isEmpty()) {
        findMatches();
        m_currentMatch = std::clamp(m_currentMatch, 0, std::max(0, static_cast<int>(m_matches.size()) - 1));
        highlightMatches();
    }
}
