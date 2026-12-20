#include "icons.h"

#include <QGuiApplication>
#include <QIconEngine>
#include <QPainter>
#include <QPainterPath>
#include <QPalette>

namespace icons {

namespace {

// Los trazos se definen en una cuadrícula de 24 × 24
constexpr qreal GridSize = 24;
constexpr qreal StrokeWidth = 1.8;

QPainterPath documentPath()
{
    QPainterPath path(QPointF(14, 3));
    path.lineTo(8, 3);
    path.quadTo(5, 3, 5, 6);
    path.lineTo(5, 18);
    path.quadTo(5, 21, 8, 21);
    path.lineTo(16, 21);
    path.quadTo(19, 21, 19, 18);
    path.lineTo(19, 8);
    path.closeSubpath();
    path.moveTo(14, 3); // esquina doblada
    path.lineTo(14, 6.5);
    path.quadTo(14, 8, 15.5, 8);
    path.lineTo(19, 8);
    path.moveTo(9, 13);
    path.lineTo(15, 13);
    path.moveTo(9, 17);
    path.lineTo(13, 17);
    return path;
}

QPainterPath folderPath(bool open)
{
    QPainterPath path(QPointF(3, 17));
    path.lineTo(3, 7);
    path.quadTo(3, 4.5, 5.5, 4.5);
    path.lineTo(8.5, 4.5);
    path.quadTo(9.5, 4.5, 10.2, 5.4);
    path.lineTo(11.5, 7);
    path.lineTo(18, 7);
    path.quadTo(20.5, 7, 20.5, 9.5);
    if (open) {
        path.lineTo(20.5, 11);
        path.moveTo(3, 17);
        path.lineTo(5.4, 12.2);
        path.quadTo(6, 11, 7.4, 11);
        path.lineTo(21, 11);
        path.quadTo(22.6, 11, 22, 12.5);
        path.lineTo(19.8, 17.8);
        path.quadTo(19.2, 19.5, 17.5, 19.5);
        path.lineTo(5.5, 19.5);
        path.quadTo(3, 19.5, 3, 17);
    } else {
        path.lineTo(20.5, 17);
        path.quadTo(20.5, 19.5, 18, 19.5);
        path.lineTo(5.5, 19.5);
        path.quadTo(3, 19.5, 3, 17);
    }
    return path;
}

class Engine : public QIconEngine
{
public:
    explicit Engine(Shape shape)
        : m_shape(shape)
    {
    }

    void paint(QPainter *painter, const QRect &rect, QIcon::Mode mode, QIcon::State state) override
    {
        const QPalette palette = QGuiApplication::palette();
        QColor color = palette.color(m_shape == Shape::Folder ? QPalette::Highlight : QPalette::Text);
        if (m_shape != Shape::Folder && mode != QIcon::Active && mode != QIcon::Selected)
            color.setAlphaF(0.65F);

        painter->save();
        painter->setRenderHint(QPainter::Antialiasing);
        painter->translate(rect.topLeft());
        painter->scale(rect.width() / GridSize, rect.height() / GridSize);
        painter->setPen(QPen(color, StrokeWidth, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
        drawShape(*painter, state == QIcon::On);
        painter->restore();
    }

    QPixmap pixmap(const QSize &size, QIcon::Mode mode, QIcon::State state) override
    {
        QPixmap pixmap(size);
        pixmap.fill(Qt::transparent);
        QPainter painter(&pixmap);
        paint(&painter, QRect(QPoint(0, 0), size), mode, state);
        return pixmap;
    }

    QIconEngine *clone() const override { return new Engine(m_shape); }

private:
    void drawShape(QPainter &painter, bool on) const
    {
        switch (m_shape) {
        case Shape::Panel:
            painter.drawRoundedRect(QRectF(3, 4, 18, 16), 4, 4);
            painter.drawLine(QPointF(9.5, 4), QPointF(9.5, 20));
            if (on) {
                painter.drawLine(QPointF(6.2, 8), QPointF(6.2, 8.1));
                painter.drawLine(QPointF(6.2, 12), QPointF(6.2, 12.1));
                painter.drawLine(QPointF(6.2, 16), QPointF(6.2, 16.1));
            } else {
                painter.drawPolyline(QPolygonF{{14, 9}, {17, 12}, {14, 15}});
            }
            break;
        case Shape::Document:
            painter.drawPath(documentPath());
            break;
        case Shape::Folder:
            painter.drawPath(folderPath(on));
            break;
        case Shape::Close:
            painter.drawLine(QPointF(7, 7), QPointF(17, 17));
            painter.drawLine(QPointF(17, 7), QPointF(7, 17));
            break;
        case Shape::Up:
            painter.drawPolyline(QPolygonF{{6, 15}, {12, 9}, {18, 15}});
            break;
        case Shape::Down:
            painter.drawPolyline(QPolygonF{{6, 9}, {12, 15}, {18, 9}});
            break;
        }
    }

    Shape m_shape;
};

} // namespace

QIcon get(Shape shape)
{
    return QIcon(new Engine(shape)); // QIcon es el dueño del motor
}

} // namespace icons
