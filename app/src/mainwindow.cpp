#include "mainwindow.h"

#include <QFileInfo>
#include <QTextBrowser>

namespace {
constexpr QSize InitialSize(900, 1000);
constexpr qreal DocumentMargin = 24;
} // namespace

MainWindow::MainWindow(QWidget *parent)
    : QMainWindow(parent)
    , m_view(new QTextBrowser(this))
{
    m_view->setFrameShape(QFrame::NoFrame);
    m_view->setOpenLinks(false);
    m_view->setUndoRedoEnabled(false);
    m_view->document()->setDocumentMargin(DocumentMargin);
    setCentralWidget(m_view);
    resize(InitialSize);
}

void MainWindow::showDocument(const QString &path, const QString &html)
{
    setWindowTitle(QFileInfo(path).fileName());
    m_view->setHtml(html);
}
