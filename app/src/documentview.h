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

signals:
    void taskClicked(int task);

protected:
    QVariant loadResource(int type, const QUrl &url) override;
    void changeEvent(QEvent *event) override;
    void paintEvent(QPaintEvent *event) override;
    void mousePressEvent(QMouseEvent *event) override;
    void mouseMoveEvent(QMouseEvent *event) override;
    void mouseReleaseEvent(QMouseEvent *event) override;

private:
    void applyHtml();
    std::optional<int> taskAt(const QPoint &point) const;
    QRectF codeBlockRect(const QTextTable &table) const;
    QImage missingImage(const QString &name) const;

    QList<QTextTable *> m_codeBlocks; // pertenecen al documento actual
    std::optional<int> m_pressedTask;
    bool m_overTask = false;
    QString m_notice;
    QString m_path;
    QString m_html; // se vuelve a aplicar al cambiar el tema
};
