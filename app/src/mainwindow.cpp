#include "mainwindow.h"

#include "core.h"
#include "documentview.h"
#include "icons.h"
#include "searchbar.h"
#include "sidebar.h"
#include "theme.h"

#include <QAction>
#include <QDesktopServices>
#include <QDir>
#include <QEvent>
#include <QFileInfo>
#include <QGuiApplication>
#include <QHBoxLayout>
#include <QLabel>
#include <QMessageBox>
#include <QShortcut>
#include <QSplitter>
#include <QStackedWidget>
#include <QTabBar>
#include <QToolButton>
#include <QToolTip>
#include <QUrl>
#include <QVBoxLayout>

#include <algorithm>

namespace {

constexpr QSize InitialSize(1100, 1000);
constexpr int SidebarWidth = 260;
constexpr int Gap = 8;
constexpr int ZoomStep = 10;
constexpr int MinZoom = 50;
constexpr int MaxZoom = 300;
constexpr QSize TabIconSize(16, 16);
constexpr QSize ButtonIconSize(20, 20);

// Un «&» suelto subrayaría la letra siguiente en la pestaña
QString tabTitle(const QString &path)
{
    return QFileInfo(path).fileName().replace(u'&', QStringLiteral("&&"));
}

} // namespace

MainWindow::MainWindow(QWidget *parent)
    : QMainWindow(parent)
    , m_splitter(new QSplitter(this))
    , m_tabs(new QTabBar)
    , m_documents(new QStackedWidget)
    , m_toggleSidebar(new QAction(icons::get(icons::Shape::Panel), QStringLiteral("Panel lateral"), this))
    , m_notice(new QLabel)
    , m_searchBar(new SearchBar)
    , m_watcher(new core::Watcher(this))
{
    connect(m_watcher, &core::Watcher::changed, this, &MainWindow::reloadDocuments);

    m_toggleSidebar->setCheckable(true);
    m_toggleSidebar->setShortcut(Qt::CTRL | Qt::Key_B);
    m_toggleSidebar->setToolTip(QStringLiteral("Panel lateral (Ctrl+B)"));
    connect(m_toggleSidebar, &QAction::toggled, this, &MainWindow::setSidebarVisible);

    // En la ventana y no en las pestañas, para que sirvan con el foco en el panel
    const auto addShortcut = [this](const QKeySequence &keys, auto action) {
        auto *shortcut = new QShortcut(keys, this);
        connect(shortcut, &QShortcut::activated, this, action);
    };
    // QKeySequence::Close es Ctrl+F4 en algunos escritorios
    addShortcut(Qt::CTRL | Qt::Key_W, [this] { closeTab(m_tabs->currentIndex()); });
    addShortcut(Qt::CTRL | Qt::Key_Tab, [this] { switchTab(1); });
    addShortcut(Qt::CTRL | Qt::SHIFT | Qt::Key_Backtab, [this] { switchTab(-1); });

    addShortcut(QKeySequence::Find, [this] { m_searchBar->open(); search(); });
    addShortcut(QKeySequence::FindNext, [this] { stepSearch(1); });
    addShortcut(QKeySequence::FindPrevious, [this] { stepSearch(-1); });
    addShortcut(QKeySequence::ZoomIn, [this] { zoom(1); });
    addShortcut(Qt::CTRL | Qt::Key_Equal, [this] { zoom(1); }); // «+» sin Mayús
    addShortcut(QKeySequence::ZoomOut, [this] { zoom(-1); });
    addShortcut(Qt::CTRL | Qt::Key_0, [this] { zoom(0); });

    connect(m_searchBar, &SearchBar::textChanged, this, &MainWindow::search);
    connect(m_searchBar, &SearchBar::stepRequested, this, &MainWindow::stepSearch);
    connect(m_searchBar, &SearchBar::closed, this, [this] {
        search();
        if (DocumentView *view = currentView())
            view->setFocus();
    });

    m_splitter->addWidget(createDocumentArea());
    m_splitter->setStretchFactor(0, 1);
    m_splitter->setChildrenCollapsible(false);
    m_splitter->setHandleWidth(Gap);
    setCentralWidget(m_splitter);
    setStyleSheet(theme::windowStyleSheet(QGuiApplication::palette()));
    resize(InitialSize);
}

// Cabecera con el botón del panel y las pestañas, sobre una tarjeta con el documento
QWidget *MainWindow::createDocumentArea()
{
    auto *toggleButton = new QToolButton;
    toggleButton->setDefaultAction(m_toggleSidebar);
    toggleButton->setIconSize(ButtonIconSize);

    m_tabs->setDrawBase(false);
    m_tabs->setExpanding(false);
    m_tabs->setMovable(true);
    m_tabs->setElideMode(Qt::ElideRight);
    m_tabs->setIconSize(TabIconSize);
    m_tabs->setFocusPolicy(Qt::NoFocus);
    connect(m_tabs, &QTabBar::currentChanged, this, &MainWindow::updateCurrentDocument);

    auto *header = new QHBoxLayout;
    header->setSpacing(Gap);
    header->addWidget(toggleButton);
    header->addWidget(m_tabs, 1);

    auto *emptyMessage = new QLabel(QStringLiteral("Elige un documento en el panel lateral"));
    emptyMessage->setAlignment(Qt::AlignCenter);
    emptyMessage->setForegroundRole(QPalette::PlaceholderText);
    m_documents->addWidget(emptyMessage);

    m_notice->setObjectName(QStringLiteral("notice"));
    m_notice->setWordWrap(true);
    m_notice->hide();

    auto *card = new QFrame;
    card->setObjectName(QStringLiteral("card"));
    auto *cardLayout = new QVBoxLayout(card);
    cardLayout->setContentsMargins(Gap, Gap, Gap / 2, Gap);
    cardLayout->addWidget(m_notice);
    cardLayout->addWidget(m_documents, 1);
    cardLayout->addWidget(m_searchBar);
    m_searchBar->hide();

    auto *area = new QWidget;
    auto *layout = new QVBoxLayout(area);
    layout->setContentsMargins(Gap, Gap, Gap, Gap);
    layout->setSpacing(Gap);
    layout->addLayout(header);
    layout->addWidget(card, 1);
    return area;
}

std::expected<void, QString> MainWindow::openDocument(const QString &path, OpenIn target)
{
    const QString absolutePath = QDir::cleanPath(QFileInfo(path).absoluteFilePath());
    for (int tab = 0; tab < m_tabs->count(); ++tab) {
        if (viewAt(tab)->path() == absolutePath) {
            m_tabs->setCurrentIndex(tab);
            viewAt(tab)->setFocus();
            return {};
        }
    }

    // Se vigila antes de leer, para no perder un cambio entre las dos cosas
    watch(absolutePath);
    const auto html = core::loadHtml(absolutePath);
    if (!html) {
        m_watcher->remove(absolutePath);
        return std::unexpected(html.error());
    }

    DocumentView *view = currentView();
    if (!view || target == OpenIn::NewTab)
        view = addTab();
    else
        m_watcher->remove(view->path());
    view->setNotice({});
    view->showDocument(absolutePath, *html);
    const int tab = m_tabs->currentIndex();
    m_tabs->setTabText(tab, tabTitle(absolutePath));
    m_tabs->setTabToolTip(tab, absolutePath);
    updateCurrentDocument();
    view->setFocus(); // las teclas de lectura sirven al momento
    return {};
}

DocumentView *MainWindow::addTab()
{
    auto *view = new DocumentView;
    m_documents->addWidget(view);
    connect(view, &DocumentView::taskClicked, this, [this, view](int task) { toggleTask(view, task); });
    connect(view, &DocumentView::linkClicked, this,
            [this, view](const QUrl &url, bool newTab) { openLink(view, url, newTab); });
    connect(view, &DocumentView::zoomRequested, this, &MainWindow::zoom);
    view->setZoom(m_zoom);

    const int tab = m_tabs->addTab(icons::get(icons::Shape::Document), QString());
    m_tabs->setTabData(tab, QVariant::fromValue(view));

    auto *closeButton = new QToolButton;
    closeButton->setIcon(icons::get(icons::Shape::Close));
    closeButton->setIconSize(TabIconSize);
    closeButton->setAutoRaise(true); // ilumina el icono al pasar el ratón
    closeButton->setToolTip(QStringLiteral("Cerrar (Ctrl+W)"));
    connect(closeButton, &QToolButton::clicked, view, [this, view] { closeTab(tabOf(view)); });
    m_tabs->setTabButton(tab, QTabBar::RightSide, closeButton);

    m_tabs->setCurrentIndex(tab);
    return view;
}

void MainWindow::toggleTask(DocumentView *view, int task)
{
    const auto html = core::toggleTask(view->path(), view->html(), task);
    if (html)
        view->refresh(*html);
    else
        QMessageBox::warning(this, QFileInfo(view->path()).fileName(), html.error());
}

// El vigilante no dice qué documento cambió: solo se redibujan los distintos
void MainWindow::reloadDocuments()
{
    for (int tab = 0; tab < m_tabs->count(); ++tab) {
        DocumentView *view = viewAt(tab);
        const auto html = core::loadHtml(view->path());
        if (!html) {
            view->setNotice(QStringLiteral("Se muestra la última versión leída: %1.").arg(html.error()));
            continue;
        }
        view->setNotice({});
        if (*html != view->html())
            view->refresh(*html);
    }
    updateCurrentDocument();
}

// El documento no es de confianza: solo se abren páginas web, correo y otros
// Markdown. Un enlace a otro tipo de archivo podría ejecutar algo
void MainWindow::openLink(DocumentView *view, const QUrl &url, bool newTab)
{
    static const QStringList webSchemes{QStringLiteral("http"), QStringLiteral("https"),
                                        QStringLiteral("mailto")};
    if (webSchemes.contains(url.scheme())) {
        QDesktopServices::openUrl(url);
        return;
    }

    const QString path = url.isLocalFile() ? QDir::cleanPath(url.toLocalFile()) : QString();
    const QString section = url.fragment(QUrl::FullyDecoded);
    if (path == view->path() && !newTab) {
        view->scrollToSection(section);
        return;
    }
    if (!Sidebar::isDocument(path)) {
        QToolTip::showText(QCursor::pos(), QStringLiteral("Tirion solo abre enlaces web y documentos Markdown"), view);
        return;
    }
    const auto opened = openDocument(path, newTab ? OpenIn::NewTab : OpenIn::CurrentTab);
    if (!opened)
        QMessageBox::warning(this, QFileInfo(path).fileName(), opened.error());
    else if (!section.isEmpty())
        currentView()->scrollToSection(section);
}

// Sin pasos, vuelve al tamaño normal
void MainWindow::zoom(int steps)
{
    m_zoom = steps == 0 ? 100 : std::clamp(m_zoom + steps * ZoomStep, MinZoom, MaxZoom);
    for (int tab = 0; tab < m_tabs->count(); ++tab)
        viewAt(tab)->setZoom(m_zoom);
}

void MainWindow::search()
{
    if (DocumentView *view = currentView())
        view->search(m_searchBar->text());
    updateSearchResult();
}

void MainWindow::stepSearch(int step)
{
    if (DocumentView *view = currentView())
        view->stepMatch(step);
    updateSearchResult();
}

void MainWindow::updateSearchResult()
{
    const DocumentView *view = currentView();
    m_searchBar->setResult(view ? view->searchResult() : QString());
}

void MainWindow::watch(const QString &path)
{
    if (!m_watcher->add(path))
        qWarning("No se puede vigilar %s: no se actualizará solo", qUtf8Printable(path));
}

void MainWindow::openFolder(const QString &path)
{
    const QString folder = QFileInfo(path).absoluteFilePath();
    if (m_sidebar)
        m_sidebar->setFolder(folder);
    else
        createSidebar(folder);
    m_toggleSidebar->setChecked(true);
    updateCurrentDocument();
}

DocumentView *MainWindow::currentView() const
{
    return viewAt(m_tabs->currentIndex());
}

DocumentView *MainWindow::viewAt(int tab) const
{
    return m_tabs->tabData(tab).value<DocumentView *>();
}

int MainWindow::tabOf(const DocumentView *view) const
{
    for (int tab = 0; tab < m_tabs->count(); ++tab) {
        if (viewAt(tab) == view)
            return tab;
    }
    return -1;
}

void MainWindow::closeTab(int tab)
{
    if (DocumentView *view = viewAt(tab)) {
        m_watcher->remove(view->path());
        m_tabs->removeTab(tab);
        m_documents->removeWidget(view);
        view->deleteLater();
        updateCurrentDocument();
    }
}

void MainWindow::switchTab(int step)
{
    if (const int count = m_tabs->count(); count > 0)
        m_tabs->setCurrentIndex((m_tabs->currentIndex() + step + count) % count);
}

void MainWindow::updateCurrentDocument()
{
    DocumentView *view = currentView();
    if (view) {
        m_documents->setCurrentWidget(view);
        if (view->searchText() != m_searchBar->text())
            view->search(m_searchBar->text());
    } else {
        m_documents->setCurrentIndex(0); // mensaje de ventana vacía
    }
    updateSearchResult();
    m_notice->setText(view ? view->notice() : QString());
    m_notice->setVisible(!m_notice->text().isEmpty());
    setWindowTitle(view ? QFileInfo(view->path()).fileName() : QString());
    if (m_sidebar)
        m_sidebar->selectDocument(view ? view->path() : QString());
}

void MainWindow::changeEvent(QEvent *event)
{
    QMainWindow::changeEvent(event);
    if (event->type() != QEvent::PaletteChange)
        return;
    // Aplicar un estilo puede volver a lanzar este evento: solo si cambia algo
    const QString style = theme::windowStyleSheet(QGuiApplication::palette());
    if (style != styleSheet())
        setStyleSheet(style);
}

void MainWindow::setSidebarVisible(bool visible)
{
    if (visible && !m_sidebar) {
        const DocumentView *view = currentView();
        createSidebar(view ? QFileInfo(view->path()).absolutePath() : QDir::currentPath());
        updateCurrentDocument();
    }
    if (m_sidebar)
        m_sidebar->setVisible(visible);
}

void MainWindow::createSidebar(const QString &folder)
{
    m_sidebar = new Sidebar;
    m_sidebar->setFolder(folder);
    m_splitter->insertWidget(0, m_sidebar);
    m_splitter->setStretchFactor(0, 0);
    m_splitter->setStretchFactor(1, 1);
    m_splitter->setSizes({SidebarWidth, width() - SidebarWidth});
    connect(m_sidebar, &Sidebar::documentRequested, this, [this](const QString &path, bool newTab) {
        const auto opened = openDocument(path, newTab ? OpenIn::NewTab : OpenIn::CurrentTab);
        if (!opened)
            QMessageBox::warning(this, QFileInfo(path).fileName(), opened.error());
    });
}
