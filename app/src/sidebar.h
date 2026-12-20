// Panel lateral con los documentos de una carpeta.
#pragma once

#include <QAbstractFileIconProvider>
#include <QFileSystemModel>
#include <QTreeView>

// Iconos de Tirion para el árbol
class SidebarIcons : public QAbstractFileIconProvider
{
public:
    QIcon icon(IconType type) const override;
    QIcon icon(const QFileInfo &info) const override;
};

class Sidebar : public QTreeView
{
    Q_OBJECT

public:
    explicit Sidebar(QWidget *parent = nullptr);

    // Si el archivo tiene una extensión de Markdown
    static bool isDocument(const QString &path);

    void setFolder(const QString &path);
    void selectDocument(const QString &path);

signals:
    void documentRequested(const QString &path, bool newTab);

protected:
    void mouseReleaseEvent(QMouseEvent *event) override;
    void keyPressEvent(QKeyEvent *event) override;
    void drawBranches(QPainter *, const QRect &, const QModelIndex &) const override {} // basta el icono

private:
    void openIndex(const QModelIndex &index, bool newTab);

    SidebarIcons m_icons; // el modelo lo usa desde su hilo: debe destruirse después
    QFileSystemModel m_model;
};
