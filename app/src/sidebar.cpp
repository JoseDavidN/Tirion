#include "sidebar.h"

#include "icons.h"

#include <QHeaderView>
#include <QKeyEvent>
#include <QMouseEvent>

namespace {
// Tipos de archivo que abre Tirion
QStringList documentFilters()
{
    return {QStringLiteral("*.md"), QStringLiteral("*.markdown")};
}

constexpr int Indentation = 18;
constexpr QSize IconSize(18, 18);
} // namespace

QIcon SidebarIcons::icon(IconType type) const
{
    return icons::get(type == Folder ? icons::Shape::Folder : icons::Shape::Document);
}

QIcon SidebarIcons::icon(const QFileInfo &info) const
{
    return icon(info.isDir() ? Folder : File);
}

Sidebar::Sidebar(QWidget *parent)
    : QTreeView(parent)
{
    // El modelo lee cada carpeta al desplegarla y se actualiza solo
    m_model.setIconProvider(&m_icons);
    m_model.setOption(QFileSystemModel::DontUseCustomDirectoryIcons);
    m_model.setFilter(QDir::AllDirs | QDir::Files | QDir::NoDotAndDotDot);
    m_model.setNameFilters(documentFilters());
    m_model.setNameFilterDisables(false);
    setModel(&m_model);

    for (int column = 1; column < m_model.columnCount(); ++column)
        hideColumn(column);
    setHeaderHidden(true);
    setFrameShape(QFrame::NoFrame);
    setIndentation(Indentation);
    setIconSize(IconSize);
    setRootIsDecorated(false);
    viewport()->setAutoFillBackground(false);
    setExpandsOnDoubleClick(false); // ya se despliega con un clic
}

bool Sidebar::isDocument(const QString &path)
{
    return QDir::match(documentFilters(), QFileInfo(path).fileName());
}

void Sidebar::setFolder(const QString &path)
{
    setRootIndex(m_model.setRootPath(path));
}

void Sidebar::selectDocument(const QString &path)
{
    // Un documento de otra carpeta no aparece en el árbol
    const bool inFolder = !path.isEmpty()
                          && !QDir(m_model.rootPath()).relativeFilePath(path).startsWith(QLatin1String("../"));
    setCurrentIndex(inFolder ? m_model.index(path) : QModelIndex());
}

void Sidebar::mouseReleaseEvent(QMouseEvent *event)
{
    const QModelIndex index = indexAt(event->position().toPoint());
    const bool onItem = index.isValid() && visualRect(index).contains(event->position().toPoint());
    QTreeView::mouseReleaseEvent(event);
    if (!onItem)
        return;
    if (event->button() == Qt::MiddleButton)
        openIndex(index, true);
    else if (event->button() == Qt::LeftButton)
        openIndex(index, event->modifiers().testFlag(Qt::ControlModifier));
}

void Sidebar::keyPressEvent(QKeyEvent *event)
{
    if (event->key() == Qt::Key_Return || event->key() == Qt::Key_Enter)
        openIndex(currentIndex(), event->modifiers().testFlag(Qt::ControlModifier));
    else
        QTreeView::keyPressEvent(event);
}

void Sidebar::openIndex(const QModelIndex &index, bool newTab)
{
    if (!index.isValid())
        return;
    if (m_model.isDir(index))
        setExpanded(index, !isExpanded(index));
    else
        emit documentRequested(m_model.filePath(index), newTab);
}
