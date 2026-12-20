#include "documentview.h"

#include "theme.h"

#include <QAbstractTextDocumentLayout>
#include <QEvent>
#include <QFileInfo>
#include <QImageReader>
#include <QMouseEvent>
#include <QPaintEvent>
#include <QPainter>
#include <QScrollBar>
#include <QTextBlock>
#include <QTextTable>

#include <utility>

namespace {

constexpr qreal DocumentMargin = 24;
constexpr qreal CodeBlockRadius = 10;
constexpr int TaskBoxWidth = 24;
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
{
    setFrameShape(QFrame::NoFrame);
    setOpenLinks(false);
    setUndoRedoEnabled(false);
    viewport()->setAutoFillBackground(false); // el fondo es la tarjeta de la ventana
    document()->setDocumentMargin(DocumentMargin);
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
    // Qt calcula los documentos largos por partes: se completa si hace falta
    if (verticalScrollBar()->maximum() < position)
        document()->documentLayout()->documentSize();
    verticalScrollBar()->setValue(position);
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
    if (!m_pressedTask) {
        QTextBrowser::mouseReleaseEvent(event);
        return;
    }
    const std::optional<int> pressed = std::exchange(m_pressedTask, std::nullopt);
    if (taskAt(event->position().toPoint()) == pressed)
        emit taskClicked(*pressed);
}

// Número de la tarea cuya casilla está en ese punto de la vista
std::optional<int> DocumentView::taskAt(const QPoint &point) const
{
    const QTextBlock block = cursorForPosition(point).block();
    if (block.blockFormat().marker() == QTextBlockFormat::MarkerType::NoMarker)
        return {};

    // Qt dibuja la casilla a la izquierda de la primera línea
    const QRect textStart = cursorRect(QTextCursor(block));
    const QRect box(textStart.left() - TaskBoxWidth, textStart.top(), TaskBoxWidth, textStart.height());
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
    setHtml(m_html);
    findCodeBlocks(*document()->rootFrame(), m_codeBlocks);
}
