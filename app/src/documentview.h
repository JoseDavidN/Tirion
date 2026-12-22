// Vista de solo lectura del documento.
#pragma once

#include <QTextBrowser>

#include <optional>

class QTextTable;

class DocumentView : public QTextBrowser
{
    Q_OBJECT

public:
    explicit DocumentView(QWidget *parent = nullptr);

    QString path() const { return m_path; }
    QString html() const { return m_html; }

    // Aviso sobre el documento, como que el archivo ya no existe
    QString notice() const { return m_notice; }
    void setNotice(const QString &notice) { m_notice = notice; }

    // path sirve para encontrar las imágenes con ruta relativa
    void showDocument(const QString &path, const QString &html);
    // Cambia el contenido sin mover la posición de lectura
    void refresh(const QString &html);

    void setZoom(int percent);
    void scrollToSection(const QString &section);

    // Resalta todas las coincidencias; un texto vacío termina la búsqueda
    void search(const QString &text);
    void stepMatch(int step);
    QString searchText() const { return m_searchText; }
    QString searchResult() const; // por ejemplo, «2 de 7»

signals:
    void taskClicked(int task);
    void linkClicked(const QUrl &url, bool newTab);
    void zoomRequested(int steps);

protected:
    QVariant loadResource(int type, const QUrl &url) override;
    bool event(QEvent *event) override;
    void changeEvent(QEvent *event) override;
    void paintEvent(QPaintEvent *event) override;
    void mousePressEvent(QMouseEvent *event) override;
    void mouseMoveEvent(QMouseEvent *event) override;
    void mouseReleaseEvent(QMouseEvent *event) override;
    void wheelEvent(QWheelEvent *event) override;
    void resizeEvent(QResizeEvent *event) override;
    void keyPressEvent(QKeyEvent *event) override;

private:
    void applyHtml();
    // Devuelve si cambió el margen
    bool centerText(const QFont &font, int width);
    void scrollTo(int position);
    void findMatches();
    void highlightMatches();
    std::optional<int> taskAt(const QPoint &point) const;
    QRectF codeBlockRect(const QTextTable &table) const;
    QImage missingImage(const QString &name) const;

    QList<QTextTable *> m_codeBlocks; // pertenecen al documento actual
    qreal m_baseFontSize;
    QString m_searchText;
    int m_searchOrigin = 0; // posición desde la que se busca mientras se escribe
    QList<QTextCursor> m_matches;
    int m_currentMatch = 0;
    std::optional<int> m_pressedTask;
    bool m_overTask = false;
    int m_wheelAngle = 0;
    QString m_notice;
    QString m_path;
    QString m_html; // se vuelve a aplicar al cambiar el tema
};
